# Proposal

## Why

The board's top bar spends its left side on a "Factory" brand that says nothing the window title does not, and the project's status sits squeezed next to the project menu. The left side should say what is going on in the project, with a breakdown of the tasks in progress by phase.

## What Changes

- The board's top bar no longer shows the brand "Factory".
- The left of the top bar starts with the project's status: "<n> task(s) in progress", followed, when any task is in progress, by a breakdown by phase in phase order, e.g. "3 tasks in progress (1 planning, 2 building)". Phases with no task are left out. The "<n> cancelled" link stays right after it.
- The project menu moves to the right of the top bar, before "Settings" and "New task". Its list opens aligned to the button's right edge so it stays inside the window; on screens 600px wide or narrower, where the bar wraps and the menu is no longer at the right, the list opens below the bar aligned to the bar's right edge instead.
- The task screen's top bar and the desktop window title ("Factory") do not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: the "Top bar" requirement: no brand, the status with its phase breakdown on the left, the project menu on the right before the actions.

## Impact

- `apps/desktop/src/board/Board.tsx`: top bar order, brand removed, status text from a pure function.
- `apps/desktop/src/board/task-text.ts`: new `inProgressSummary` function.
- `apps/desktop/src/App.css`: `.brand` removed; `.menu-list` anchored to the right of its button, and to the top bar's right edge at ≤600px.
- Tests: `Board.test.tsx`, `task-text.test.ts`.
- No HTTP API, CLI, stored file or Rust change.

## Evidence

Before/after screenshots of the board's top bar on the web board served by `factory serve`, with a project that has tasks in several in-progress phases, plus one with the project menu open at desktop width and one at phone width (390×844).

## Manual checks for the reviewer

- In the Tauri desktop window, the top bar reads well and the open project menu stays inside the window.
