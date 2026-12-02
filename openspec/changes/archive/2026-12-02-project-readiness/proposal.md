# Proposal

## Why

The factory lets a task start in a project that cannot run it. In a real run (2026-12-02, `yarrtube`, config straight from `factory init` with every phase commented out), "Start planning" moved the task to planning and created its worktree. The scheduler's preflight then refused to start an agent: no playbook was declared for any phase. That reason only showed in `factory scheduler status`. The app said "Waiting on you: no agent is running" with no reason, and nothing would start once the config was fixed.

## What Changes

- **Project readiness.** A project is ready when:
  - the factory's own dependencies are there: `git` and `gh` installed, `gh` logged in, the agent's command installed;
  - the config values a run needs are valid;
  - the program of every check and command the project declares is on the server's `PATH`;
  - every agent phase declares a playbook that exists in the playbooks directory.

  Readiness is a list of named missing items, so it can later take requirements declared by a playbook or phase.
- **BREAKING: code `project-not-ready` replaces `not-ready-to-run`**, with the message "project '<project>' is not ready: <missing>".
- **Refuse to start in a project that is not ready.** These are refused, changing nothing, with the list of what is missing:
  - `plan`, refused before the worktree is created;
  - `build`;
  - `run` / "Start agent".

  `add` stays allowed.
- **The run preflight becomes the project's readiness.** It covers all phases, not just the task's phase and the ones after it.
- **The scheduler skips the tasks of a project that is not ready**, without recording anything on the task. A queued task shows why. It starts by itself once the project is ready again, with no `run` or `resume` needed.
- **Readiness reaches the clients:**
  - on every project of the board (`GET /tasks`) and of `GET /projects`;
  - in the `init` reply, right after the config is written;
  - as a `changed` event with `task: null` whenever a project's readiness flips.
- **The task view carries `problem`**: why the task's last run from the queue did not start or failed. Today only `GET /scheduler` has it.
- **The board shows a project that is not ready**, with the reasons, and disables "Start planning" and "Start agent" there. A task that waits on an agent says why no agent runs, instead of "no agent is running".

## Capabilities

### New Capabilities
- `project-readiness`: what makes a project ready to run tasks, how it is checked, and how often.

### Modified Capabilities
- `agent-runs`: the preflight before any agent starts is the project's readiness, all phases included.
- `scheduler`: the tasks of a project that is not ready are skipped and resumed once it is ready; the queue shows why.
- `worktrees-and-pull-requests`: the `gh` check is part of readiness, cached for 60 s, and refuses with `project-not-ready`.
- `task-lifecycle`: `plan` and `build` are refused in a project that is not ready, `add` is not; the task view gains `problem`; `list --all` carries readiness.
- `project-setup`: the `init` reply and the projects listing carry readiness.
- `http-api`: the project and board views carry `readiness`.
- `live-events`: a readiness flip publishes `changed` with `task: null`.
- `desktop-board`: the board shows a project that is not ready, disables its starts, and says why an idle task has no agent.
- `desktop-task-screen`: the task screen does the same for its moves.

## Impact

- `factory-core`:
  - a readiness check (service and view) built from the existing checks (`AgentRunner::check`, `PullRequestRepository::check`, playbook resolution, `program()` of declared commands);
  - `TaskRunner`'s preflight, `TaskPlanner`, `PlanReviewer::build`;
  - the init, project, board and task views.
- `factory-server`: the scheduler's eligibility and problems, a readiness cache (`gh auth status` takes ~0.4 s over the network), and the events on a flip.
- `factory-cli`: the text output of `init`, `projects` and `list --all`.
- `apps/desktop`: `task-text.ts` (need and sentences), `TaskCard`, `WaitingStrip`, `TaskAside`, the board header.
- Docs: README (error codes, Configuration), `docs/how-it-works.md` (preflight), `docs/server.md`, `docs/desktop-app.md`, `docs/todo.md` §10.

```mermaid
---
title: Modules touched
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  subgraph core[factory-core]
    readiness[project readiness]:::new
    runner[TaskRunner preflight]:::changed
    planner[TaskPlanner / PlanReviewer]:::changed
    views[init / project / board / task views]:::changed
  end
  subgraph server[factory-server]
    sched[scheduler]:::changed
    events[events]:::changed
  end
  subgraph cli[factory-cli]
    text[init / projects / list text]:::changed
  end
  subgraph app[apps/desktop]
    board[board + task screen]:::changed
  end
  readiness --> runner
  readiness --> planner
  readiness --> views
  readiness --> sched
  sched --> events
  views --> text
  views --> board
```
