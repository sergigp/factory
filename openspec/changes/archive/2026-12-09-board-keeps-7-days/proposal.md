# Proposal

## Why

Ended tasks leave the board after 3 days, often before the human has looked back at them (a weekend is enough to lose them). Keeping a week of ended tasks on the board makes "Done recently" a real weekly view; the Archive then holds only what is older than that week.

## What Changes

- An ended (closed or cancelled) task stays out of the archive for 7 days, today included, instead of 3: it is archived once it ended before the local midnight 6 days before today.
- The board's "Done recently" lists tasks ended in those 7 days; `factory list` and its routes keep them.
- `factory list --archived`, the archive routes and the Archive screen list only tasks ended before those 7 days, so they show fewer tasks. Nothing is stored or moved: tasks ended 3 to 6 days ago simply come back to the board.
- Texts that say "3 days" (the Archive's empty text, CLI help, README, docs) say "7 days".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: "Archived tasks", "Lists leave archived tasks out" and "List archived tasks" move from 3 to 7 days.
- `desktop-board-sections`: "Which section a task goes in" and "Done recently rows" take the board's 7 days.
- `desktop-archive`: the empty text says "more than 7 days ago"; its Purpose says 7 days.

## Impact

- `crates/factory-core`: `BOARD_DAYS` and the doc comments and tests that rely on 3 days.
- `crates/factory-cli`: `list --archived` help text.
- `apps/desktop`: `shared/board-days.ts`, the Archive's empty text, the fake seed, unit tests.
- `e2e-tests/tests/archive.spec.js`: its archived task must end more than 7 days ago.
- `README.md`, `docs/server.md`, `docs/testing.md`.
- No stored format changes; no migration.
