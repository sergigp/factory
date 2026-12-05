# Proposal

## Why

The scheduler's queue decides which task an agent takes next, but the board only hints at it ("i of n in the queue") and nobody can change it: the order is always oldest change first. A human who wants one task done sooner has no way to say so.

## What Changes

- A "Queue · <n>" button in the board's top bar opens a Queue dialog: the tasks at work, then every project's queued tasks in the order the scheduler will start them, each naming its project and saying whether it is paused or has a problem.
- Each queued row can be dragged to another place (native HTML5 drag and drop), or moved with its "Move up" / "Move down" buttons.
- New route `POST /api/v1/scheduler/queue/move` `{project, task, position}`: puts a queued task at a 0-based place of the whole queue and answers the scheduler status; `not-found` if the task is not queued; publishes `changed` for the task.
- The scheduler keeps the order a move leaves (`queue_order` in `scheduler.json`, saved before it takes effect) and starts tasks in that order; tasks that join the queue later go after, by the usual rule.
- A task's manual place lasts only while it stays queued: once it starts, or no longer waits on an agent, its place is forgotten.
- The Tauri window sets `dragDropEnabled: false`, so the webview gets HTML5 drag events (the app uses no native file drops).

## Capabilities

### New Capabilities
- `desktop-queue`: the Queue dialog of the board: what it lists and how a human reorders the queue from it.

### Modified Capabilities
- `scheduler`: queue order takes the manual order first; new requirement to move a task in the queue; `scheduler.json` also keeps `queue_order`.
- `http-api`: the project and scheduler routes add `POST /scheduler/queue/move`.
- `desktop-board`: the top bar gets the Queue button between the status and the project menu.

## Impact

- `crates/factory-server/src/scheduler/` (`mod.rs`, new `queue_order.rs`, `pauses.rs`, `file_pause_repository.rs`, `tests.rs`).
- `crates/factory-server/src/http/` (`mod.rs` route, `scheduler.rs` handler, `dto.rs` request, `tests.rs`).
- `apps/desktop/src/api/` (`factory.ts`, `http-factory.ts`, `fake-factory.ts`), `app/app-context.ts`, `App.tsx`, `board/Board.tsx`, new `dialogs/QueueDialog.tsx`, `App.css`.
- `apps/desktop/src-tauri/tauri.conf.json`.
- `e2e-tests/tests/queue.spec.js`.
- Stored file: `scheduler.json` gains an optional `queue_order`; files of earlier versions read as no manual order. No new dependency.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged callers)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph desktop[apps/desktop]
    Board[board/Board]:::changed
    QueueDialog[dialogs/QueueDialog]:::new
    App[App + app-context]:::changed
    FactoryApi[api/factory + http + fake]:::changed
    Tauri[src-tauri/tauri.conf.json]:::changed
  end
  subgraph server[crates/factory-server]
    Http[http/scheduler + dto + router]:::changed
    Scheduler[scheduler/mod]:::changed
    QueueOrder[scheduler/queue_order]:::new
    Pauses[scheduler/pauses]:::changed
    Repo[scheduler/file_pause_repository]:::changed
    Serve[serve loop: schedule passes]
  end
  subgraph cli[crates/factory-cli]
    CliStatus[scheduler status]
  end
  Board --> App
  App --> QueueDialog
  QueueDialog --> FactoryApi
  FactoryApi --> Http
  Http --> Scheduler
  Scheduler --> QueueOrder
  Scheduler --> Pauses
  Scheduler --> Repo
  Serve --> Scheduler
  CliStatus --> Http
```

## Evidence

- A screenshot of the board's top bar with the Queue button, and of the Queue dialog listing running and queued tasks of two projects.
- A short video (or before/after screenshots) of a row dragged to a new place, with `factory scheduler status` printed before and after showing the new order.

## Manual checks for the reviewer

- In the Tauri desktop window (not the browser), drag a queued row to another place and see the queue reorder: `dragDropEnabled: false` lets the webview receive the drag.
