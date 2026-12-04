# Proposal

## Why

Cancel works from every phase, but not at every moment: while an agent is at work it ignores
the cancel, its worktree is deleted under it, and it keeps running for up to an hour. And a
cancelled task disappears from the board (only a "<n> cancelled" link finds it), while the
human expects it to end up with the finished tasks, in Closed.

## What Changes

- Cancelling a task an agent is at work on first stops that agent (SIGTERM to its process
  group, 5 s grace, then SIGKILL), lets no other agent start for it, records no stall, then
  cancels as today.
- A cancel refused after its agent was stopped (e.g. `work-would-be-lost`) leaves the task in
  its phase with a scheduler `problem`, so no fresh agent is started behind the human's back.
- `POST …/cancel` gets a handler of its own (same route, same body, same replies).
- The board shows cancelled tasks in the Closed column, as quiet cards reading
  "Cancelled <day> <Mon>". Phase `cancelled` is unchanged in the CLI, the API and stored files.
- **BREAKING (board only)**: the "<n> cancelled" top-bar link and the "Cancelled tasks" dialog
  are removed; a cancelled task's record is removed from its task screen, as today.
- The cancel dialog says "The agent at work on it is stopped." when an agent runs the task.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: cancel stops the agent at work on the task first.
- `agent-runs`: an agent session can be stopped for its task alone.
- `scheduler`: what the scheduler does while a task it drives is cancelled.
- `desktop-board`: cancelled tasks shown in Closed; cancelled link and dialog removed.
- `desktop-task-screen`: the cancel dialog says the agent at work is stopped.

## Impact

- `crates/factory-core`: `AgentHost` (per-session stop), `ClaudeAgentRunner` (honours it).
- `crates/factory-server`: `Scheduler` (`halt`, `Halt`), HTTP cancel handler and route,
  test support agents that honour a stop.
- `apps/desktop`: `Board`, `TaskCard`, `App`, `app-context`, `CancelDialog`;
  `CancelledDialog` removed.
- `e2e-tests`: cancel of a task whose agent is at work; refusals spec no longer expects the
  "1 cancelled" link.
- No stored file format, CLI or HTTP contract change.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, red = removed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[factory-core]
    host[AgentHost]:::changed
    runner[ClaudeAgentRunner]:::changed
    canceller[TaskCanceller]
    taskrunner[TaskRunner]
  end
  subgraph server[factory-server]
    cancel[http tasks::cancel]:::new
    router[http router]:::changed
    scheduler[Scheduler]:::changed
    factory[Factory]
  end
  subgraph desktop[apps/desktop]
    board[Board]:::changed
    card[TaskCard]:::changed
    dialog[CancelDialog]:::changed
    cancelled[CancelledDialog]:::removed
    app[App / app-context]:::changed
  end
  cli[factory cancel CLI]
  cli --> router
  dialog --> router
  router --> cancel
  cancel --> scheduler
  cancel --> factory
  factory --> canceller
  scheduler --> host
  taskrunner --> runner
  runner --> host
  app --> board
  board --> card
```

## Evidence

- A terminal session: a task whose (fake) agent is at work is cancelled with `factory cancel`;
  `factory status --json` then shows `phase: cancelled`, `agent_running: false`, and the
  agent's process is gone.
- A screenshot of the board with a cancelled task in the Closed column reading
  "Cancelled <date>", and no "<n> cancelled" link in the top bar.

## Manual checks for the reviewer

- In the Tauri desktop window, a cancelled card in Closed reads as quietly as a closed one
  (visual judgement).
