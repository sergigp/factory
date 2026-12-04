# Proposal

## Why

While an agent runs, a board card reads "Agent is planning · NaN h NaN min": the board
computes an elapsed time from `agent_started_at`, which a factory server older than that
field leaves out. And the time the card shows is the wrong one: what matters is how long
the task has spent in its phase, not how long the current agent session has run, and
that time must stop while the task waits on a human.

## What Changes

- Every task view gets a `phase_clock`: `{ "seconds", "since" }`, the time the task has
  spent in its current phase while not blocked. It starts when the task enters a phase
  an agent works in, stops when the task gets blocked (needs-human, round cap reached,
  worktree missing, plan gap) and starts again when a human answers. Null in backlog,
  ready-to-build, published, closed and cancelled.
- The board's status line follows it: "Agent is planning · 23 min", "Waiting on you:
  1 question · 40 min" (that time does not move while the task waits on you).
- The card no longer says the agent session's time. The Logs tab's scheduler line
  still does ("An agent has been at work for 23 min.").
- A time that is not known (field missing from an old server, null, not a valid time)
  is left out: the app never shows "NaN".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: "Task view shape" adds `phase_clock`.
- `desktop-board`: "Task status line" shows the phase time; "Elapsed time" says what
  an unknown time is.

## Impact

- `crates/factory-core/src/domain/task/`: new `PhaseClock`, replayed from the task's
  history; `Task::phase_clock`.
- `crates/factory-core/src/views/`: new `PhaseClockView`; `TaskView.phase_clock`.
- `apps/desktop/src/api/factory.ts`: `Task.phase_clock`, `Task.agent_started_at`
  optional.
- `apps/desktop/src/app/time.ts`, `apps/desktop/src/board/task-text.ts`: the status
  line and the Logs tab's scheduler line.
- HTTP API: one new field in every task view (`GET /tasks` and command replies). No CLI
  text or stored-file change: the clock is derived from the history already stored, so
  existing tasks get it at once.

```mermaid
---
title: Modules the phase clock touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  subgraph core[factory-core]
    clock[domain/task/phase_clock.rs]:::new
    task[domain/task/task.rs]:::changed
    clockView[views/phase_clock_view.rs]:::new
    taskView[views/task_view.rs]:::changed
  end
  subgraph server[factory-server]
    route["GET /tasks, command replies"]
  end
  subgraph desktop[apps/desktop]
    api[api/factory.ts]:::changed
    time[app/time.ts]:::changed
    text[board/task-text.ts]:::changed
    card[TaskCard]
    screen[TaskScreen heading]
    logs[LogsTab]
  end
  task --> clock
  taskView --> task
  taskView --> clockView
  route --> taskView
  text --> time
  text --> api
  card --> text
  screen --> text
  logs --> text
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

## Evidence

Screenshots of the board from a real server: a planning card with its agent at work
reading "Agent is planning · <1 min"; the same task after the agent asked a question,
reading "Waiting on you: 1 question · <time>", with two `GET /tasks` reads a minute apart
showing the same `phase_clock` with `since` null; and a card served with `phase_clock`
and `agent_started_at` removed, reading "Agent is planning" with no "NaN".
