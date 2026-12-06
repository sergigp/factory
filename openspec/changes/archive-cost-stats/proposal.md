## Why

The Archive lists finished tasks but not what they cost or how long agents worked on them, and today both can only be rebuilt by reading every agent log on each request. The "Archive" artboard adds Took and Cost columns, cost sorts, group totals and a "Last 30 days" aside, and the Archive screen built in `task-archive` still has one-off styles the design system should own.

## What Changes

- Every task stores what its agents spent, by phase (planning, building, verification, publishing, review; revise counts as review): cost and agent time (seconds agent sessions ran). Each phase session adds its cost (its log's `result` line) and its duration when it ends. Tasks stored before this are filled once from their logs when the server starts. Stored file: `task.json` gains `usage`.
- "Took" is **agent time**: the summed duration of the task's agent sessions, not wall clock.
- The archived list (`GET /projects/{p}/archive`, `factory list --archived`) gives each task `cost_usd` and `agent_seconds`, and takes `sort` `newest` (default), `cost` (most expensive first) or `longest` (most agent time first). CLI: `--sort`; its text lines gain took and cost columns.
- New `GET /api/v1/projects/{p}/archive/stats`: over tasks closed or cancelled in the last 30 days (today included), `tasks_merged`, `spent_usd`, `median_agent_seconds`, `median_cost_usd` and `cost_by_phase`.
- Desktop Archive screen, as the artboard: header "‹ Board" · "Archive" · "tasks closed or cancelled before today" with the project menu, Archive, Settings and New task; a table with Task, Outcome, PR, Took, Cost and Closed columns; group headers "This week · 6 tasks · $164" (Newest first only; other sorts are one flat list); sort "Newest first", "Most expensive", "Longest"; aside "Last 30 days" (tasks merged, spent, median agent time, median per task), "Where the money went" (bar and legend by phase colour) and "How it works".
- Design library (`apps/desktop/src/ui`): stat tile, cost bar, filter chips, search field, grouped table and outcome badge, on the tokens of `App.css`; the Archive uses them instead of one-off styles.
- The fake factory sorts, prices and sums its archive the same way; the e2e fake agent ends its sessions with a `result` line costing $1.50.
- Out: phase chip colours and the shared link style (task `board-feedback-design-system`); usage in `factory status` or the task view; a CLI verb for the stats.

## Capabilities

### New Capabilities

- `task-usage`: cost and agent time stored on each task by phase, recorded at session end, backfilled once.

### Modified Capabilities

- `task-lifecycle`: cost and agent time in the archived list, its sort, the archive stats.
- `http-api`: `sort` on the archive route; the archive stats route.
- `cli`: `list --archived --sort`; took and cost in the archived list text.
- `desktop-archive`: header, table columns, group totals, sorts, the aside's stats and cost bar.
- `desktop-shell`: the fake archive's cost, agent time, sorts and stats.

## Impact

- `crates/factory-core`: `TaskUsage`, `PhaseUsage`, `Task.usage`, `ArchiveSort`, `ArchivePage.sort`, `ArchiveStats`, `ArchiveFinder::stats`, `TaskUsageRecorder`, `TaskRunner` recording at session end, `Command::BackfillUsage`, `Query::Archive.sort`, `Query::ArchiveStats`, `ArchiveStatsView`, `ArchivedTaskView.{cost_usd, agent_seconds}`.
- `crates/factory-server`: `GET /projects/{p}/archive/stats`, `sort` query, `Factory::backfill_usage` at start.
- `crates/factory-cli`: `list --archived --sort`, HTTP transport for `sort` and the stats.
- `apps/desktop`: `api/` types, HTTP and fake factories; `archive/` screen, aside, text helpers; `ui/` library components; `board/TopBarLinks`; `App.css`.
- `e2e-tests`: fake agent `result` line; archive spec.
- Stored files: `task.json` gains optional `usage`; a record without it is filled from its logs at server start. No new dependencies.

```mermaid
---
title: "Modules the change touches (green = new, yellow = changed, plain = unchanged caller)"
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  subgraph core[factory-core]
    task[domain/task: task, task_usage, archive, archive_sort, archive_stats]:::changed
    runner[services/task_runner.rs]:::changed
    recorder[services/task_usage_recorder.rs]:::new
    finder[services/archive_finder.rs]:::changed
    api[api + views]:::changed
  end
  subgraph server[factory-server]
    http[http/projects.rs]:::changed
    start[server.rs + factory.rs]:::changed
    sched[scheduler]
  end
  subgraph cli[factory-cli]
    list[cli/list.rs + http_transport]:::changed
  end
  subgraph desktop[apps/desktop]
    screen[archive/ArchiveScreen + ArchiveAside]:::changed
    ui[ui/ library]:::changed
    dapi[api: http + fake]:::changed
  end
  sched --> runner
  runner --> task
  start --> recorder
  http --> api
  list --> api
  api --> finder
  finder --> task
  screen --> ui
  screen --> dapi
```

## Complexity

**Level:** high · a stored-format addition with a backfill, a new route, core sort/stats logic, and a restyled screen across core, server, CLI, desktop and e2e.

## Evidence

- `factory list --archived --sort cost` and `curl …/archive/stats` output against a server on a temporary `FACTORY_HOME` with a backfilled task.
- Screenshots of the Archive screen (fake factory) next to the attached artboard: table, group totals, "Most expensive" flat list, the aside's tiles and cost bar; and an archived task's screen.

## Manual checks for the reviewer

- In the Tauri window, the Archive's look against the "Archive" artboard (spacing, type, bar colours): visual judgement.
