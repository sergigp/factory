# Proposal

## Why

When a run goes wrong the task screen does not say why. In a real run (2026-12-02) a task sat in planning with "Waiting on you: no agent is running": the scheduler's preflight had refused to start its agent, but that reason only lived in the server's memory (`factory scheduler status`), and the screen's "Agent sessions" section is hidden when no session exists, so it showed nothing. What the factory did with a task is mostly not recorded: the history has the moves, a failed gate keeps only the names of its checks, how an agent that reported ended is dropped, and the server's run errors are lost on restart. In alpha this is what debugging runs needs.

## What Changes

- The server keeps a per-task log of what the factory did, `tasks/<slug>/logs/factory.jsonl`, appended as it happens and kept across restarts: a run refused or failed with its reason, each agent session's end (how it ended, how long it ran, its log), and each gate round with every check and its output.
- **BREAKING** (stored layout): agent session logs move from `tasks/<slug>/logs/<time>-<phase>.jsonl` to `tasks/<slug>/logs/agents/<time>-<phase>.jsonl`. Logs of existing tasks are not migrated nor read: in alpha they are dropped. Log names in the API stay the same.
- A new query, `timeline`, merges the task's history with its factory log into one list, newest first. Each agent session is one entry with its phase, how it ended, what it reported (`done`, `needs-human`, `plan-gap`, or nothing) and its log name.
- HTTP: `GET /api/v1/projects/{p}/tasks/{t}/timeline`. No new event: every append comes with a move or a run the server already announces with `changed`, which clients already read the task again on.
- CLI: `factory log <task>` prints the timeline (`--json` for the view).
- Task screen: an always-visible Logs tab showing the timeline, with each gate round's checks and output, "Open log" on each session, and an empty state that says why no agent has run (from the scheduler's status). The "Agent sessions" list now shows each session's outcome from the server.

Out of scope: a server-wide view (queue across projects, server errors); logging the checks a human runs from the app ("Run the checks now"); retention or rotation of the logs (they go with the task).

## Capabilities

### New Capabilities
- `task-timeline`: the per-task factory log (`logs/factory.jsonl`: what is written, when, its format: run failures, session ends, gate rounds) and the merged timeline query with its session outcomes.

### Modified Capabilities
- `agent-runs`: session logs move to `logs/agents/`; a refused run changes nothing in the task's record but is written to its factory log.
- `http-api`: new task route `/timeline`.
- `cli`: new verb `log <TASK>` and its text form.
- `desktop-task-screen`: the Logs tab; sessions show their outcome and are listed from the timeline.

## Impact

- `crates/factory-core`: a new task log port and its file adapter; `FactoryPaths` (session logs under `logs/agents/`, the factory log); the task runner (run failures, session ends) and the advancer (gate rounds) write entries; a timeline query, service and view; the logs listing reads `logs/agents/`.
- `crates/factory-server`: the `/timeline` route. The scheduler is unchanged: the run writes its own failures.
- `crates/factory-cli`: the `log` verb.
- `apps/desktop`: `Factory.timeline`, the HTTP and fake implementations, the Logs tab, sessions from the timeline.
- Stored files: `tasks/<slug>/logs/factory.jsonl` (new), `tasks/<slug>/logs/agents/` (moved). No migration.
- Docs: `docs/how-it-works.md` (task files), `docs/server.md` (routes), `docs/desktop-app.md`.

```mermaid
---
title: task-logs - modules touched
---
flowchart LR
  subgraph core[factory-core]
    port[TaskLog port + file adapter]:::new
    timeline[timeline query + view]:::new
    paths[FactoryPaths]:::changed
    runner[TaskRunner]:::changed
    advancer[TaskAdvancer]:::changed
    logs[log listing]:::changed
  end
  subgraph server[factory-server]
    sched[Scheduler]
    route[GET .../timeline]:::new
  end
  subgraph cli[factory-cli]
    verb[factory log]:::new
  end
  subgraph app[apps/desktop]
    tab[Logs tab]:::new
    sessions[Agent sessions]:::changed
  end
  runner --> port
  advancer --> port
  sched --> runner
  timeline --> port
  route --> timeline
  verb --> route
  tab --> route
  sessions --> route
  runner --> paths
  logs --> paths
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

Colours: green = new, yellow = changed, red = removed, plain = unchanged.
