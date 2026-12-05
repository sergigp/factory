# Proposal

## Why

The board's top bar counts tasks per phase, which says nothing about where agents (and tokens) are being spent right now, and nothing about how much of the Claude usage window is left. Adding a task flashes its long description on a card for seconds before the AI title replaces it, and the Queue dialog opens with a blue focus ring on a row's button.

## What Changes

- Top bar: the "<n> tasks in progress (…)" status is replaced by one item per agent at work now, across every project: "<title> · <phase> · <elapsed>" (prefixed "<project>: " for another project), or "No agent at work".
- Top bar: "Claude usage: <n>% · resets <time>" from the 5-hour window, shown while known and not past its reset.
- Scheduler status gains `claude_usage` (`{percent, resets_at}` or null): the latest `rate_limit_event` five-hour utilization read from the logs of the server's own agent sessions, kept until its reset time passes.
- The board reads the scheduler status every 5 seconds while any agent is at work, so the usage and the agents stay current.
- Task views gain `title_pending` (server only): true while the title agent is making the task's title. A failed title now publishes `changed` so the board sees it drop.
- A card whose title is pending shows a skeleton: a spinner and "Naming the task…", no description and no actions; it becomes the titled card when the title arrives (or the description card if the title fails).
- The Queue dialog opens with the focus on the dialog itself, so no focus ring shows on its rows.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: top bar shows agents at work and Claude usage instead of per-phase counts; cards of tasks whose title is pending show a skeleton; scheduler status followed while agents work.
- `desktop-queue`: the dialog opens focused on itself, with no focus ring on a row.
- `task-titles`: `title_pending` in task views; a failed title publishes `changed`.
- `scheduler`: status carries `claude_usage`, read from the agents' session logs.

## Impact

- `crates/factory-core`: new `ClaudeUsage` (parse of a log tail), `ClaudeUsageView`; `SchedulerView.claude_usage`; `TaskView.title_pending`.
- `crates/factory-server`: scheduler notes usage from running and just-ended session logs; `Factory` tracks tasks being titled and overlays `title_pending` on task replies; failed title publishes `changed`.
- `apps/desktop`: `Board` top bar, `TaskCard` skeleton, `Dialog`/`QueueDialog` focus, `useScheduler` watching, `task-text` functions, API types and fakes.
- `e2e-tests`: fake title agent can be held; fake agent prints a usage event.
- HTTP API: additive fields `claude_usage` on `GET /scheduler`, `title_pending` on task views. No stored file changes. No new dependencies.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    CU[domain/agent/claude_usage]:::new
    CUV[views/claude_usage_view]:::new
    SV[views/scheduler_view]:::changed
    TV[views/task_view]:::changed
  end
  subgraph server[factory-server]
    SCH[scheduler]:::changed
    FAC[factory]:::changed
    HTTP[http tasks / projects]:::changed
    CLI[factory-cli scheduler / run]
  end
  subgraph desktop[apps/desktop]
    BOARD[board/Board]:::changed
    CARD[board/TaskCard]:::changed
    TT[board/task-text]:::changed
    QD[dialogs/QueueDialog + Dialog]:::changed
    UB[app/useBoard]:::changed
  end
  CU --> SCH
  CUV --> SV --> SCH
  TV --> FAC --> HTTP
  SV --> CLI
  SCH --> UB --> BOARD
  HTTP --> CARD
  TT --> BOARD
```

## Evidence

- Screenshot of the board's top bar with two agents at work and "Claude usage: 64% · resets 18:00".
- Screenshot (or short video) of a new task's skeleton card with its spinner, then the titled card.
- Screenshot of the Queue dialog just opened, with no blue ring.

## Manual checks for the reviewer

- In the Tauri desktop window, open the Queue dialog with the mouse and with the keyboard: no ring on open; Tab still shows the ring on buttons.
