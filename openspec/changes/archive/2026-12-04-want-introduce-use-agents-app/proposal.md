# Proposal

## Why

A task is shown on the board by its description, which can run to ten lines: recognising a task means reading all of it. The factory already runs agents for the phases; it can also run a small one for itself, and the first job for one is a short title per task.

## What Changes

- The factory server runs a **title agent** (the project's `[agent] command`, model `sonnet`, no tools, plain text out, 2-minute limit) that turns a task's description into a title of at most 10 words, grammar optional.
- A title is made **in the background right after a task is added**: the add answers at once, as today, with `title: null`; the title arrives a few seconds later and the server publishes `changed` for the task, so the board shows it live.
- **On server start**, every open task (not closed, not cancelled) without a title gets one, one task at a time. This covers tasks added before this change and retries titles that failed.
- A failed title agent never affects the task: it keeps no title and is shown by its description. The failure is said on the server's error stream.
- Every task view (HTTP JSON, `factory status --json`) gets a `title` field, string or null. `factory status` (and every verb that shows a task) prints a `title:` line before `description:` when the task has one.
- The task's record (`tasks/<slug>/task.json`) gets an optional `title`; files without it are read as untitled. Making a title changes neither `updated_at` nor the history.
- The board shows the title, or the description while there is none, on cards, the waiting strip, the task screen header (full description stays its tooltip), the cancel dialog's subtitle and the cancelled-tasks dialog. The task screen's side keeps the full description.

## Capabilities

### New Capabilities
- `task-titles`: the short title of a task, made by the factory's title agent: when it is made, how the agent is run, what is kept of its answer, what happens when it fails, and where the title is stored and shown in the API.

### Modified Capabilities
- `cli`: the task view text gets a `title:` line.
- `desktop-board`: task cards, the waiting strip and the cancelled-tasks dialog show the title, falling back to the description.
- `desktop-task-screen`: the screen header and the cancel dialog's subtitle show the title, falling back to the description.

## Impact

- `factory-core`: the task entity and its record (new optional `title`), a new task-title value object, a new title service, a new app-agent port with a Claude adapter and an in-memory fake, a new `Title` command of the API, the task view (`title` field and text line), the wiring (`Ports`, `Services`).
- `factory-server`: `Factory` titles a task in the background after each add and titles the open untitled tasks when the server starts.
- `apps/desktop`: the `Task` shape, a heading helper, and five components that show a task's name.
- `e2e-tests`: the fake agent answers title requests from a scripted file; a new spec for the title flow.
- `crates/factory-cli/tests/agents_of_the_server.rs`: its stand-in agent refuses title requests, so only phase sessions start it.
- No new dependency. HTTP routes and CLI verbs unchanged; JSON task views gain a field.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[crates/factory-core]
    task[domain/task: Task, TaskTitle]:::changed
    titler[services/task_titler]:::new
    agent[repositories/claude_app_agent]:::new
    api[api: Command::Title]:::changed
    view[views/task_view]:::changed
    wiring[wiring: Ports, Services]:::changed
  end
  subgraph server[crates/factory-server]
    factory[factory.rs]:::changed
    launch[server.rs launch]:::changed
    http[http/tasks.rs add]
    sched[scheduler]
  end
  subgraph desktop[apps/desktop]
    heading[board/task-text: taskHeading]:::changed
    screens[TaskCard, WaitingStrip, TaskScreen, CancelDialog, CancelledDialog]:::changed
  end
  http --> factory
  launch --> factory
  factory --> api
  api --> titler
  titler --> agent
  titler --> task
  sched --> view
  screens --> heading
```

## Evidence

- A screenshot of the board with a long-description task shown by its title, and of its task screen with the title in the header and the full description at the side (fake title agent).
- A terminal session: `factory add "<long description>"`, then `factory status <slug>` showing the `title:` line a few seconds later (fake title agent).

## Manual checks for the reviewer

- With a real, logged-in `claude`, add a task with a long description and judge whether the title it gets is a fair, short summary.
