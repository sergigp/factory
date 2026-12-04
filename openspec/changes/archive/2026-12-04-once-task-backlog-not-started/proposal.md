## Why

A task captured in the backlog cannot be changed: a typo or a better brief means removing it and adding it again. Until planning starts nothing depends on the description (no worktree, no branch, no agent), so a human should be able to rewrite it in place.

## What Changes

- New human move: edit the description of a task in `backlog`. Any other phase refuses with `illegal-move` ("cannot edit a task in <phase>").
- Same validation as `add`: a blank description is refused (`invalid-input`, "task description must not be empty").
- An edit that changes the description clears the task's title, records an `edited` history entry and bumps `updated_at`; the server then asks the title agent for a new title, as after an add. An edit to the same text (after trimming) changes nothing.
- A title made from the old description that arrives after the edit is dropped, not stored.
- Offered on every surface: CLI verb `factory edit <TASK> <DESCRIPTION>`, HTTP `POST /projects/{p}/tasks/{t}/edit` with `{description}`, and on the board's task screen an "Edit description" control beside the description of a backlog task.
- The board says the new history event as "You edited the description."

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: new requirement "Edit a backlog task"; `edited` joins the history events.
- `task-titles`: a title is made again after an edit; a title made from an older description is not stored.
- `cli`: the `edit <TASK> <DESCRIPTION>` verb.
- `http-api`: the `edit` verb on a task, with body `{description}`.
- `desktop-task-screen`: editing the description beside a backlog task; the `edited` history sentence.

## Impact

- `crates/factory-core`: `Task::edit` transition, new `TaskEditor` service, `Command::Edit` and its dispatch, `TaskTitler` guard against stale titles, wiring.
- `crates/factory-server`: `edit` verb in the task verb handler with `EditRequest`; `Factory::execute` titles again after an edit.
- `crates/factory-cli`: `edit` verb, its command file, HTTP transport mapping.
- `apps/desktop`: `Factory.edit` (HTTP and fake), edit control in `TaskAside`, history sentence.
- `e2e-tests`: a titles spec step for editing.
- Docs: `docs/implementation-notes.md`, `docs/phases.md`.
- No stored format change: `edited` is a new history event string in the existing `history` array; `title` was already optional.

```mermaid
---
title: Modules the edit touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph desktop[apps/desktop]
    aside[TaskAside]:::changed
    fapi[Factory http + fake]:::changed
    text[task-text historySentence]:::changed
  end
  subgraph cli[factory-cli]
    verb[edit verb]:::new
    transport[http_transport]:::changed
  end
  subgraph server[factory-server]
    act[tasks::act]:::changed
    fac[Factory::execute]:::changed
  end
  subgraph core[factory-core]
    cmd[Command::Edit + commands::edit]:::changed
    editor[TaskEditor]:::new
    task[Task::edit]:::changed
    titler[TaskTitler]:::changed
    repo[TaskRepository]
  end
  aside --> fapi --> act
  verb --> transport --> act
  act --> fac --> cmd --> editor --> task
  editor --> repo
  fac --> titler --> repo
```

## Evidence

- A terminal session: `factory add`, `factory edit <slug> "<new description>"` showing the new description and no title, then `factory status <slug>` showing the new title; `factory edit` with a blank description refused.
- Screenshots of the task screen of a backlog task: the edit control open, and after saving with the new description and the history line "You edited the description."
