# Proposal

## Why

The phase bar across the task screen (Backlog → … → Closed) takes room and says little. The human wants the task's phase as one clearly visible label beside the task, with how long the task has been in that phase.

## What Changes

- The task screen no longer shows the phase bar, nor the "Cancelled" line in its place, for any task.
- The side of the task screen starts with a "Phase" section: the task's phase as a label ("Planning", "Ready to build", "Cancelled", …) in the tone of where the task stands, and "In this phase: <time>".
- The time in the phase is counted from when the task entered its current phase (its latest history entry that moved it into that phase, or its creation for the backlog) to now, refreshed while the screen is open. It reads "just now" under a minute, then "1m", "59m", "1h", "1h 5m", "2d 3h 5m": minutes resolution, zero parts left out.
- A task whose history does not say when it entered its phase shows the label without the time.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-task-screen`: the "Phase bar" requirement is removed; a "Phase beside the task" requirement and a "Time in the phase" requirement are added.

## Impact

- `apps/desktop/src/task/TaskScreen.tsx`: the phase bar goes.
- `apps/desktop/src/task/TaskAside.tsx`: the new "Phase" section at the top of the side.
- `apps/desktop/src/app/time.ts`: a formatter for the time in the phase.
- `apps/desktop/src/board/task-text.ts`: when the task entered its phase, read from its history.
- `apps/desktop/src/App.css`: the phase bar's styles go; the label's are added.
- `e2e-tests/tests/happy-path.spec.js`: the task page step asserts the phase label.
- No server, HTTP API, CLI or stored-file change: the history the board already receives has what is needed.

```mermaid
---
title: "Modules touched. Colours: green = new, yellow = changed, red = removed, plain = unchanged"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph desktop["apps/desktop"]
    TaskScreen:::changed
    PhaseBar:::removed
    TaskAside:::changed
    time["app/time.ts"]:::changed
    taskText["board/task-text.ts"]:::changed
    css["App.css"]:::changed
    Board["board screens"]
  end
  subgraph server["factory-server"]
    detail["GET task detail (history)"]
  end
  TaskScreen --> TaskAside
  TaskScreen -.-> PhaseBar
  TaskAside --> time
  TaskAside --> taskText
  Board --> taskText
  TaskAside --> detail
```

## Evidence

Screenshots of the task screen before and after: a task waiting on the human (e.g. ready to build) and a cancelled task, showing the side's "Phase" section and no phase bar.

## Manual checks for the reviewer

- Visual judgement: the phase label is clearly visible at the top of the side, in the desktop window and the web board.
