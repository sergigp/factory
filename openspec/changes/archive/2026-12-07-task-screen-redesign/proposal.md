## Why

The task screen is still the old layout: a tab strip (Overview, Plan, Questions, Activity, Logs) and a long side that stacks the phase, a move box, the route, the description, images, usage and activity. The board was redesigned around "who has to act" and the design library in `App.css`; the task screen should follow it so a task says at a glance what needs you, what the agent is doing and where the task is (designs `task-needs-you.png`, `task-running.png`, `task-backlog.png`).

## What Changes

- **State card** on top of the task screen, chosen by the task's need, with one primary move worded as what happens next: amber **Needs you** (questions, findings, plan gap, blocked, plan verdict, approve, blocked in merging), white **Agent running** with a phase-coloured top edge and the live tail, grey **Not started** (backlog) with "Start planning", and a neutral card with today's sentences and buttons for every other need. It replaces the Overview tab and the side's move box.
- **Documents** replace the tabs: a list grouped under Request, Plan, Decisions, Proof, Usage and Agents, each row with a short count or state, and the selected document in a card beside it: Your request, Proposal, Design, Specs, Tasks, Questions, Findings, Checks, Changes, Pull request, Cost and tokens, Sessions and logs, Activity. A document with nothing is left out (Checks shows "not run yet" once the task has a worktree).
- **Your request** is rendered Markdown with its images and "Copy"; in the backlog it is edited in place (Read / Edit, Markdown and live preview side by side, saved by itself 2 s after typing stops and at once on leaving Edit, the screen, or on "Start planning", which waits for the save), with images added and removed.
- **Fact side** (340 px): title with "#n", slug and branch, phase badge and agent status, the pull request card, Phases with time spent in each, Cost total with "Detail ▸", the latest 4 activity entries with "All activity ▸", and Actions (route, "Open worktree in VS Code", "Copy into a new task", "Cancel task", or only "Delete task" in the backlog, "Remove record" for a task closed today).
- **Top bar**: "‹ Board" (or "‹ Archive"), the project, and "<i> of <n> waiting on you · Next ›" or "Next task ›". The title moves to the side.
- **Removing an image** of a backlog task: new `DELETE /api/v1/projects/{p}/tasks/{t}/attachments/{name}`, refused outside the backlog (`illegal-move`) and for a name the task does not list (`attachment-not-found`); the desktop's `detach`, in the HTTP and fake factories.
- The fake factory's sample data gains a task in each state the screen shows (plan gap, images, pull request with failing CI and comments, changes, a live log), so each card and document shows something with `npm run dev:fake`.
- **Removed**: the tab list "Task views" and its keyboard rules, the Overview, the side's "Phase path", "Usage", "Images" and description sections, "Edit description" / "Save description", "See all activity".
- **Not now**: "Stop agent" (the factory has no call that stops only the agent), renaming the title, a Screenshots document, draft tasks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-task-screen`: rewritten around the state card, the documents and the fact side; tab requirements removed.
- `desktop-task-activity`: "Open log" opens the log from any document; the Activity tab becomes the Activity document.
- `desktop-board`: the elapsed-time scenarios name the Sessions and logs document instead of the Logs tab.
- `desktop-board-activity`: a row's sentence is "as the task's activity says it", not "the Activity tab".
- `task-attachments`: removing an image of a backlog task.
- `http-api`: the `DELETE …/attachments/{name}` route.
- `desktop-shell`: the fake factory removes images and its sample data covers every state of the task screen.

## Impact

- `crates/factory-core`: `Task::ensure_detachable`, `AttachmentRepository::delete`, `TaskDetacher` service, `Command::Detach`, wiring.
- `crates/factory-server`: `DELETE …/attachments/{name}` → `tasks::detach`.
- `crates/factory-cli`: `http_transport` maps `Command::Detach` (no new verb).
- `apps/desktop`: `api/` (`Factory.detach`, HTTP and fake factories, seed), `app/useAutosave.ts`, `task/` (new `StateCard`, `NeedsYouCard`, `AgentRunningCard`, `NotStartedCard`, `StandingCard`, `DocumentList`, `RequestDocument`, `TasksDocument`, `ChecksDocument`, `PullRequestDocument`, `PullRequestCard`, `PhasesSection`, logic `task-documents.ts`, `phase-times.ts`, `task-checklist.ts`, `state-card-text.ts`; rewritten `TaskScreen`, `TaskAside`, `QuestionsPanel`; removed `TaskTabs`, `task-tabs.ts`, `PhasePath`, `phase-path.ts`, `UsageSection` from the side), `App.css` building blocks.
- `e2e-tests`: task specs moved to the new locators; a spec for the backlog request editor.
- Stored files: none changed. No new dependencies.
- Docs: `docs/desktop-app.md`, `docs/server.md`.

```mermaid
---
title: "Modules the change touches (green = new, yellow = changed, red = removed, plain = unchanged caller)"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  subgraph core[factory-core]
    task[domain/task/task.rs]:::changed
    repo[file_attachment_repository]:::changed
    detacher[services/task_detacher.rs]:::new
    cmd[api: command, commands]:::changed
  end
  subgraph server[factory-server]
    http[http/tasks.rs + mod.rs]:::changed
  end
  subgraph cli[factory-cli]
    transport[http_transport.rs]:::changed
  end
  subgraph desktop[apps/desktop]
    dapi[api: factory, http, fake, seed]:::changed
    screen[task/TaskScreen]:::changed
    card[task/StateCard + cards]:::new
    docs[task/DocumentList + documents]:::new
    aside[task/TaskAside]:::changed
    tabs[task/TaskTabs, task-tabs, PhasePath]:::removed
  end
  http --> cmd
  transport --> http
  cmd --> detacher
  detacher --> task
  detacher --> repo
  screen --> card
  screen --> docs
  screen --> aside
  docs --> dapi
```

## Complexity

**Level:** high · the whole task screen is rebuilt (most of `TaskScreen.test.tsx`, `TaskAside.test.tsx` and several e2e specs rewritten), plus a small new server route.

## Evidence

- Screenshots of the task screen in the three designed states (needs you with a question, agent running, backlog editing with images) and of the Tasks, Checks and Pull request documents, taken on the fake board.
- `curl -X DELETE …/attachments/01-x.png` answers against a server on a temporary `FACTORY_HOME`: 200 on a backlog task, 409 `illegal-move` on a planning task.

## Manual checks for the reviewer

- In the Tauri window, the three states against the attached designs (spacing, colours, the 340 px side): visual judgement.
