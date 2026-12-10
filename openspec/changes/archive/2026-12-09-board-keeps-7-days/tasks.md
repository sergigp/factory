# Tasks

## 1. Factory core and CLI

- [x] 1.1 Set `BOARD_DAYS` to 7 in `crates/factory-core/src/domain/task/task.rs` and fix the "last 3 days" doc comments in `task_summary.rs` and `views/task_view.rs`; verify `cargo test -p factory-core` passes
- [x] 1.2 Update or add core/API tests for the scenarios in `specs/task-lifecycle` (archived at 7 days, not at 6 or 3; `list` keeps a task closed 6 days ago; archived tasks ordered at 8 and 9 days) so tests that seeded tasks ended 3–6 days ago as archived now seed older ones; verify `cargo test --workspace` passes
- [x] 1.3 Change the `list --archived` help in `crates/factory-cli/src/cli/mod.rs` and the `list` rows in `README.md` and `docs/server.md` to say 7 days; verify `grep -rn "3 days" crates README.md docs/server.md` finds none about the board

## 2. Desktop

- [x] 2.1 Set `BOARD_DAYS` to 7 in `apps/desktop/src/shared/board-days.ts`, change the Archive's empty text to "more than 7 days ago" and the "last 3 days" comments in `api/factory.ts`; update `board-sections.test.ts`, `DoneRecentlySection.test.tsx`, `ArchiveScreen.test.tsx` and `TaskScreen.test.tsx` to the 7-day scenarios of `specs/desktop-board-sections` and `specs/desktop-archive`; verify the desktop unit tests and typecheck pass
- [x] 2.2 Move the fake seed's archive-only tasks (`fake-seed.ts`) so the board keeps a week of Done recently and the Archive still shows tasks of this and last week; verify with `npm run dev:fake` that the board and Archive both show rows

## 3. End to end

- [x] 3.1 Make `e2e-tests/tests/archive.spec.js` end its archived task more than 7 days ago and update the row in `docs/testing.md`; verify the e2e archive spec passes
