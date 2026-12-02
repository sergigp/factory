# Proposal

## Why

Three glitches in the board leave the human stuck or misinformed: a task added but refused planning can only be re-added (and is refused as a duplicate), cancelling a backlog task claims a branch is kept that never existed, and clicking a notification about a project no longer listed opens a "task not found" screen in another project.

## What Changes

- New task dialog: when the add goes through but planning is refused, the dialog stays open in an "added" state: it says the task is in the backlog, shows the refusal, stops offering to add, and offers "Start planning", which only asks to plan the task already added. Closing it leaves the task in the backlog.
- Cancel dialog: on success it says "Cancelled. The branch <branch> is kept." only when the task had a branch, and just "Cancelled." otherwise (a backlog task).
- Notification click: when the board is loaded and the notification's project is not on it, the app stays where it is (screen, dialog, refusal untouched) and says "<project> is no longer on the board.".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board`: "New task dialog" — planning refused after the add leaves the dialog in an added state that retries only the planning.
- `desktop-task-screen`: "Cancel dialog" — the success notice mentions the branch only when the task had one.
- `desktop-shell`: "Notification permission and clicks" — a click about a project no longer listed opens nothing and says so.

## Impact

- `apps/desktop/src/dialogs/NewTaskDialog.tsx`, `apps/desktop/src/app/moves.ts` (`addTask` no longer starts planning; the dialog does), their tests.
- `apps/desktop/src/dialogs/CancelDialog.tsx` and its test.
- `apps/desktop/src/App.tsx` (notification click handler) and a new App-level test of notification clicks.
- No change to the server, the CLI, the HTTP API, stored files or agents.
