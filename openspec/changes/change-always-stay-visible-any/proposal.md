# Proposal

## Why

A task's change (its plan files) disappears from the task screen whenever the task needs something else (questions, findings, failed checks), it is listed in alphabetical order (design before proposal), and nothing on the board says how far a build has got. Watching a task means opening files by hand and guessing.

## What Changes

- The task screen shows the change under every panel, whatever the task's phase or need, as a "Change" section; with no plan files yet it says so.
- The change lists `proposal.md`, then `design.md`, then `tasks.md`, then every other file by path; the first in that order is selected.
- Readability quick wins in the change: the `tasks.md` tab says its progress ("tasks.md · 3/8"), ticked tasks are shown muted and struck through, headings get a clear hierarchy, the file chosen stays chosen while the task is read again.
- While an agent works on a task, its screen reads the task again every 5 seconds, so the change grows as the agent writes it.
- The factory's task JSON gains `plan_progress`: `{ "done": n, "total": n }` for a task in building whose plan has a `tasks.md` with checkboxes, null otherwise.
- A building card on the board shows "<done> of <total> tasks done" with a progress bar; while any agent builds, the board is read again every 5 seconds so the bar moves.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: the task view gains `plan_progress`.
- `desktop-board`: building cards show build progress; the board is read again while an agent builds.
- `desktop-task-screen`: the change is shown under every panel, ordered proposal, design, tasks, rest; tasks.md tab shows progress; the screen is read again while an agent works.

## Impact

- `crates/factory-core`: new `PlanProgress` and `PlanFile` domain types, a `PlanRepository` port over the worktree's plan folder, `TaskLister` fills `plan_progress` for building tasks, `TaskView` serialises it.
- `apps/desktop`: `Task` type, `TaskCard`, `TaskScreen`, `PlanViewer`, `useBoard` hooks, fake factory, CSS.
- HTTP API: every task JSON (`GET /api/v1/tasks`, task status) carries `plan_progress`; additive, older clients ignore it.
- `e2e-tests`: fake agent gains a plan with `tasks.md` and a building behaviour that ticks tasks.
- No stored-file format change, no new dependency.

```mermaid
---
title: Modules the change touches (green new, yellow changed, plain unchanged callers)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    progress[PlanProgress / PlanFile]:::new
    planrepo[FilePlanRepository]:::new
    lister[TaskLister]:::changed
    view[TaskView]:::changed
    wiring[wiring]:::changed
  end
  subgraph server[factory-server]
    http[GET /tasks, task status]
  end
  subgraph desktop[apps/desktop]
    card[TaskCard]:::changed
    screen[TaskScreen]:::changed
    viewer[PlanViewer]:::changed
    hooks[useBoard hooks]:::changed
    fake[fake factory]:::changed
  end
  cli[factory list / status]
  wiring --> lister --> planrepo
  lister --> progress
  lister --> view --> http
  view --> cli
  http --> hooks --> card
  hooks --> screen --> viewer
```

## Evidence

- Screenshot of the board with a building card showing "2 of 5 tasks done" and its bar.
- Screenshot of a task screen in verification with findings, the Change section below them, files in order proposal, design, tasks, specs.
- Screenshot of `tasks.md` rendered with ticked tasks muted.

## Manual checks for the reviewer

- Visual judgement of the readability changes (heading sizes, muted ticked tasks, progress bar) in the Tauri window.
