## Why

A task sent back by building or verification for a plan gap looks like any failed task: "Planning stopped: plan gap: …", a Checks panel, "Fix the cause in the worktree…" and an optional comment, behind "See what failed". The human cannot tell that the task already got further and came back, the gap's reason shows twice in full in the history, and an "agent started" entry gives no way to its session log.

## What Changes

- The task view gains `plan_gap`: where a plan gap sent the task back from and the agent's reason, while that gap blocks the task; null otherwise.
- The board and task screen get a **plan-gap** need, separate from "blocked": the waiting card says "Sent back from <Phase>: the plan must change." and offers "Decide"; the status line reads "Waiting on you: decide how the plan changes".
- The task screen shows a plan gap as a decision: "Sent back from <Phase>: the plan must change", the agent's reason as what to decide, and that the code built so far is kept; no Checks section. Beside it, a required "Your decision for the planner" sent with "Send decision, plan again".
- The "Phase" section shows the phase path the task went through, a phase it came back to marked with its pass ("Planning · 2nd pass").
- History beside the task: a move that repeats the note of the agent's report just before it (`done`, `plan-gap`) drops the note; notes over 140 characters are cut with "more" / "less".
- History entries "An agent started <phase>." offer "Open log", which opens that agent's session log.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: the task view shape gains `plan_gap`.
- `desktop-board`: the plan-gap need, its status line, and its waiting card sentence and move.
- `desktop-task-screen`: the plan-gap main panel and decision, the phase path, deduplicated and collapsible history notes, and history links to session logs.

## Impact

- `crates/factory-core`: `Task::plan_gap`, a `PlanGap` read model, `PlanGapView` and the `plan_gap` field of `TaskView` (so `factory status --json`, `factory list --json` and every HTTP reply that shows a task carry it).
- `apps/desktop`: `api/factory.ts` (`PlanGap`, `Task.plan_gap`), `board/task-text.ts` (need, sentences), `board/WaitingStrip.tsx`, `task/TaskScreen.tsx`, `task/TaskAside.tsx`, new `task/PlanGapPanel.tsx`, `task/PlanGapDecision.tsx`, `task/PhasePath.tsx`, `task/HistoryList.tsx`, `task/phase-path.ts`, `task/history-lines.ts`; the fake factory (`api/fake-task.ts`) models plan gaps and agent starts.
- `e2e-tests/tests/findings.spec.js`: the "change the plan" flow follows the new screens.
- No stored-file change: `plan_gap` is derived from the stored task and its history. No new dependencies.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    task[domain/task/task.rs]:::changed
    plangap[domain/task/plan_gap.rs]:::new
    view[views/task_view.rs]:::changed
    gapview[views/plan_gap_view.rs]:::new
    board[views/project_board_view.rs]
  end
  subgraph server[factory-server]
    http[http/tasks.rs]
  end
  subgraph desktop[apps/desktop]
    api[api/factory.ts + fake-task.ts]:::changed
    text[board/task-text.ts]:::changed
    strip[board/WaitingStrip.tsx]:::changed
    screen[task/TaskScreen.tsx]:::changed
    aside[task/TaskAside.tsx]:::changed
    panel[task/PlanGapPanel + PlanGapDecision]:::new
    path[task/PhasePath + phase-path.ts]:::new
    hist[task/HistoryList + history-lines.ts]:::new
  end
  task --> plangap
  view --> gapview
  view --> task
  board --> view
  http --> view
  api --> text
  text --> strip
  text --> screen
  screen --> panel
  aside --> panel
  aside --> path
  aside --> hist
```

## Evidence

- Screenshots of the board's waiting card for a plan gap ("Sent back from Verification: the plan must change." with "Decide"), and of its task screen: the plan-gap panel, the decision beside it, the phase path with "Planning · 2nd pass", and the history with the reason once.
- A screenshot of the history with a long note cut behind "more", and of the log dialog opened from an "An agent started …" entry.
- `factory status <task> --json` output of a task blocked by a plan gap, showing `plan_gap`.

## Manual checks for the reviewer

- In the Tauri window, the phase path and the plan-gap panel read well at the narrowest window width (visual judgement).
