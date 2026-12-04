# Proposal

## Why

While an agent runs, a board card reads "Agent is planning · NaN h NaN min". The board
checks `agent_started_at` against `null` only; a factory server older than that field
(a server started before it shipped, still running) leaves it out of the task's JSON, so
the board computes an elapsed time from a missing value.

## What Changes

- The board treats `agent_started_at` as not known when it is null, missing from the
  task's JSON, or not a valid time, and then says the agent's status without an elapsed
  time ("Agent is planning", "An agent is at work.").
- Nothing changes on the server: a current server already sends `agent_started_at`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: "Elapsed time" says what an unknown `agent_started_at` is (null,
  missing or not a valid time), on the card and in the Logs tab's scheduler line.

## Impact

- `apps/desktop/src/api/factory.ts`: `Task.agent_started_at` may be absent.
- `apps/desktop/src/board/task-text.ts`: the card's status line and the Logs tab's
  scheduler line leave the elapsed time out when the start is not known.
- Tests: `task-text.test.ts`, `TaskCard.test.tsx`, `LogsTab.test.tsx`, and a step in
  `e2e-tests/tests/live-updates.spec.js`.
- No HTTP API, CLI or stored-file change.

## Evidence

A screenshot of a board card with a running agent served with `agent_started_at`
removed from the task's JSON, reading "Agent is planning" with no "NaN"; and one served
with it, reading "Agent is planning · <1 min".
