# Proposal

## Why

When the Claude account runs out of usage, every agent session ends at once with "You've hit your 5-hour limit · resets 8:30pm" and exit status 1. The factory takes each one for an `agent stalled` round and starts the next agent right away, so within seconds every waiting task burns its rounds and ends blocked on a human (seen on 2026-12-04: three stalls in 7 seconds, then `round cap reached`). The factory should recognise the limit, wait for it to reset, and start again by itself.

## What Changes

- An agent session whose Claude Code output says the usage limit was reached ends as "the agent hit the Claude usage limit, which resets at <time>", read from the session's own log (`api_error: usage_limit_reached`, `resetsAt`).
- Such a session that left nothing counts no round and changes nothing on the task; its run ends after that phase.
- The server's scheduler then starts no agent from the queue, and lets no run go on to its next phase, until the reset time (15 minutes from now when the log gives no reset time, or one already past). The next pass after the reset starts agents again.
- The wait is saved in `scheduler.json` (`usage_limit_resets_at`), so a restarted server keeps waiting; files without it read as no wait.
- The scheduler status gains `usage_limit_resets_at` (null when not waiting); `factory scheduler status` prints a `limit:` line.
- `run <task>` still starts a task at once while waiting; `scheduler resume` (or `run`) without a project ends the wait.
- The board and the task's Logs tab say "Waiting: the Claude usage limit resets at <time>" on queued tasks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-runs`: a new way a session ends (usage limit), recognised from the session log; such a session is not a stall and ends the run.
- `scheduler`: waits for the usage limit to reset; status field; persisted in `scheduler.json`; resume ends the wait.
- `task-timeline`: `session-ended` can say the agent hit the usage limit.
- `cli`: the scheduler text has a `limit:` line while waiting.
- `desktop-board`: a `limited` need and its status line.
- `desktop-task-screen`: the Logs tab's scheduler line for a task waiting on the usage limit.

## Impact

- `crates/factory-core`: `AgentExit` (new variant), `ClaudeAgentRunner` (reads the session log after the process ends), `TaskRunner` (no stall, run ends), `SchedulerView` (field and text).
- `crates/factory-server`: `Scheduler` (hold, clock), `Pauses` and `FilePauseRepository` (`usage_limit_resets_at` in `scheduler.json`), `RunEvents` (sets the hold), `server.rs` wiring (clock).
- `apps/desktop`: `SchedulerStatus` type, fake factory, `task-text.ts` (`limited` need, status and scheduler lines).
- `e2e-tests`: fake agent `usage-limit` behaviour, one new spec.
- Stored files: `scheduler.json` gains an optional field; existing files are read unchanged.
- HTTP: `GET /scheduler` and pause/resume answers gain `usage_limit_resets_at`. No new route, no new dependency.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    exit[AgentExit]:::changed
    claude[ClaudeAgentRunner]:::changed
    runner[TaskRunner]:::changed
    view[SchedulerView]:::changed
  end
  subgraph server[factory-server]
    sched[Scheduler]:::changed
    pauses[Pauses + FilePauseRepository]:::changed
    events[RunEvents]:::changed
    srv[server.rs]:::changed
    http[GET /scheduler]
  end
  subgraph cli[factory-cli]
    cmd[scheduler status]
  end
  subgraph desktop[apps/desktop]
    text[task-text.ts]:::changed
    api[SchedulerStatus]:::changed
  end
  e2e[e2e fake agent + spec]:::new
  claude --> exit
  runner --> exit
  events --> sched
  sched --> pauses
  sched --> view
  http --> view
  cmd --> view
  srv --> sched
  api --> text
```

## Evidence

- A terminal session against a server with a temporary `FACTORY_HOME` and a fake agent that prints the real usage-limit lines: `factory history <task>` with no `agent stalled`, `factory scheduler status` with the `limit:` line, then `factory scheduler resume` and the agent starting again.
- A screenshot of the board with a card reading "Waiting: the Claude usage limit resets at <time>".
