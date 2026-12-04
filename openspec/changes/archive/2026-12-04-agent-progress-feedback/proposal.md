## Why

It is hard to tell whether a task's agent is making progress. A running task only says "agent running", with no idea of for how long. A task whose agent cannot start (a project that is not ready, a run that failed) reads like any other task waiting on an agent unless you ask `factory scheduler status`. A finished phase goes by unnoticed unless it ends waiting on you. The Logs tab loses the hour of anything older than today, and an agent session's log is a wall of JSON.

## What Changes

- The task view gets `agent_started_at`: when the session at work started, null when no agent runs.
- The task view's `problem` also carries the `project-not-ready` message for a task that waits on an agent in a project that is not ready, as the scheduler's queue already does.
- `factory status` says `agent: running since <time>`.
- The event stream gets a new kind, `run-failed`, published after `changed` when the scheduler records a problem for a task.
- Board: a card whose agent runs shows for how long ("Agent is building · 23 min"). A card that waits on an agent shows the scheduler's view of it: queued with its place, paused, or the problem.
- Task screen: the Logs tab line, the running session's row and the side say for how long the agent has run.
- Times in the Logs tab and the agent sessions list always carry the hour: "11:42" today, "3 Dec 11:42" before, with the year when it is not this year.
- The agent session dialog reads the agent's stream-json log as a transcript: the agent's text, one line per tool call (opened to its input and result), failed results in danger tone, a summary from the session's result (duration, turns, cost), and a "Raw" toggle to the log as it is. A session at work is followed live.
- Desktop notifications, besides the existing `waits-on-human` ones:
  - a phase ended and the task stays with agents (checks passed and the next phase starts, or a round was counted and the agent tries again);
  - a run failed (`run-failed`);
  - a project stopped being ready, or became ready again.

## Capabilities

### New Capabilities
- `agent-transcript`: How the front end reads an agent session's stream-json log: the transcript entries, the summary, what is shown raw, and following a session at work.

### Modified Capabilities
- `task-lifecycle`: the task view's shape gains `agent_started_at`; `problem` includes the not-ready message.
- `cli`: `factory status` says since when the agent runs.
- `scheduler`: a queued task's problem is the same on the task view as on the scheduler status.
- `live-events`: the `run-failed` event kind.
- `desktop-board`: card timers and the scheduler's state on cards waiting on an agent.
- `desktop-task-screen`: times with the hour, how long the agent has run, the session dialog as a transcript, followed live.
- `desktop-shell`: notifications for ended phases, failed runs and readiness changes.

## Impact

- `crates/factory-core`: task view and the task lister (`agent_started_at` from the task's history).
- `crates/factory-server`: the scheduler's problems on task views, the `run-failed` event.
- `apps/desktop`: time helpers, the task card, the Logs tab and side, the log dialog and a new transcript reader, the `Factory` interface (following a log; the HTTP and fake implementations), the notifier.
- `docs/server.md`, `docs/desktop-app.md`: the new event kind, field and notifications.
- HTTP API: one added field on every task view, one added event kind. Nothing removed. No stored file changes.

```mermaid
---
title: What agent-progress-feedback touches
---
flowchart LR
    subgraph core["factory-core"]
        view["task view"]:::changed
        lister["task lister"]:::changed
    end
    subgraph server["factory-server"]
        sched["scheduler problems"]:::changed
        events["event kinds"]:::changed
        logs["logs follow route"]
    end
    subgraph desktop["apps/desktop"]
        api["Factory interface"]:::changed
        board["task card"]:::changed
        logstab["Logs tab and side"]:::changed
        dialog["log dialog"]:::changed
        transcript["transcript reader"]:::new
        notifier["notifier"]:::changed
    end
    lister --> view
    sched --> view
    events --> api
    logs --> api
    api --> board
    api --> logstab
    api --> dialog
    dialog --> transcript
    api --> notifier
    classDef new fill:#d4f5d4,stroke:#2e7d32
    classDef changed fill:#fff1c2,stroke:#b58900
```

Colours: green = new, yellow = changed, plain = unchanged.
