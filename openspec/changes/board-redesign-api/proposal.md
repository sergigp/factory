## Why

The board and task screen redesign needs data the server does not send yet: a project-wide activity feed, the state of a task's pull request, the agent slots, how long queued tasks wait, the log a running agent writes, how much a branch changes, and a short live tail of each running agent on its card.

## What Changes

- New `GET /api/v1/projects/{p}/activity?before=<RFC 3339>&limit=<n>`: the timeline entries of every task of the project, newest first, each with its task's `task` slug and `title`; `limit` 1–200 (default 50), `before` exclusive, for paging.
- Every task view gains `pull_request_status`: `{ state: open|merged|closed, review: none|approved|changes-requested, up_to_date, checks: [{ name, result: passed|failed|pending|skipped }] }`, recorded on the task by each pull request watch; null until the first watch.
- The status of a task (`GET …/tasks/{t}`, `factory status --json`) gains `changes`: `{ files, insertions, deletions }` of its branch against its base, null without a worktree.
- Task views served by the server gain `current_log`: the name of the log of the session at work on the task, null when none.
- `GET …/logs?follow=true` takes `tail=N`: only the last N lines written so far, then each new one. Without `tail`, unchanged.
- Desktop API (`apps/desktop/src/api`): `activity()`, `Task.pull_request_status`, `Task.changes`, `Task.current_log`, `SchedulerStatus.max_agents`, queue entries' `waiting_since`, and `followLog(…, tail?)`, in the HTTP factory and the fake one.
- Board: each card of a task with an agent running shows a live tail of its current log: the last 5 tool calls or messages, one line each, with a cursor.
- Out: "Stop agent" (item 7 of the brief), split into its own task as the brief allows; screenshots and archive.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-timeline`: project activity.
- `http-api`: the activity route.
- `pull-request-review`: the pull request status recorded by a watch and shown in the task view.
- `task-lifecycle`: changed files in the task status.
- `scheduler`: `current_log` in the task views the server answers with.
- `live-events`: `tail` when following a log.
- `desktop-board`: the live tail on running cards.

## Impact

- `crates/factory-core`: `Query::Activity`, `ActivityFinder` service, `ActivityLimit`, `ActivityView`; `PullRequestStatus` (+ `ReviewState`, `CiCheck`, `CheckResult`) on `Task`, read by `GithubPullRequestRepository::find_review` and stamped by `PullRequestWatcher`; `BranchChanges` and `WorktreeRepository::find_changes`, `BranchChangesFinder`; `TaskView` gains `pull_request_status`, `changes`, `current_log`.
- `crates/factory-server`: `GET /projects/{p}/activity`; `Scheduler::with_problems` fills `current_log`; a watch that only changes the pull request status publishes `changed`; `logs?follow=true&tail=N`.
- `apps/desktop`: `api/factory.ts`, `http-factory.ts`, `fake-factory.ts`, `fake-task.ts`, `fake-seed.ts`; new `board/LiveTail.tsx`, `board/live-tail.ts`, `board/useLiveTail.ts`; `board/TaskCard.tsx`.
- `e2e-tests`: a fake-agent behaviour that prints tool calls and holds; a live tail test.
- Stored files: the task record gains an optional `pull_request_status`; a record without it reads as none. No new dependencies.
- Docs: `docs/server.md`, `docs/desktop-app.md`.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    activity[services/activity_finder.rs]:::new
    changes[services/branch_changes_finder.rs]:::new
    watcher[services/pull_request_watcher.rs]:::changed
    task[domain/task/task.rs + pull_request status]:::changed
    gh[github_pull_request_repository.rs]:::changed
    git[git_worktree_repository.rs]:::changed
    view[views/task_view.rs + activity_view.rs]:::changed
  end
  subgraph server[factory-server]
    http[http/projects.rs + tasks.rs]:::changed
    stream[http/log_stream.rs]:::changed
    sched[scheduler/mod.rs]:::changed
  end
  subgraph desktop[apps/desktop]
    api[api/factory + http + fake]:::changed
    card[board/TaskCard.tsx]:::changed
    tail[board/LiveTail + live-tail + useLiveTail]:::new
    transcript[task/agent-transcript.ts]
    dialog[dialogs/LogDialog.tsx]
  end
  http --> activity
  http --> changes
  http --> stream
  sched --> watcher
  watcher --> gh
  watcher --> task
  changes --> git
  card --> tail
  tail --> api
  tail --> transcript
  dialog --> api
```

## Evidence

- `curl` output of `GET /api/v1/projects/<p>/activity?limit=5` and of a task's status with `changes`, `current_log` and `pull_request_status`, against a server on a temporary `FACTORY_HOME`.
- A screenshot of the board with a running card showing its live tail.

## Manual checks for the reviewer

- In the Tauri window, the live tail on a running card reads well at the narrowest column width (visual judgement).
