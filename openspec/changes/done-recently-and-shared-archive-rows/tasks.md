# Tasks

The implementation exists on the `archive-tweaks` branch (PR #68); each task is checked against it.

## 1. Walking skeleton

- [x] 1.1 `BOARD_DAYS`, `boardStart`, `DoneRow`, `endedText`, `weekdayMonthDay` exist and are wired into Done recently and the Archive; `GroupedTable` and `OutcomeBadge` are gone. Verify: `npm run typecheck` in `apps/desktop` and `cargo build --workspace` pass.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_archive_a_task_ended_before_the_last_three_days_only` passes (`cargo test -p factory-core`).
- [x] 2.2 `it_should_leave_archived_tasks_out_of_the_list` passes (`cargo test -p factory-core`).
- [x] 2.3 `it_should_leave_archived_tasks_out_of_the_board` passes (`cargo test -p factory-server`).
- [x] 2.4 `should start the board's days at the local midnight two days before today` passes (vitest).
- [x] 2.5 `should take only the tasks closed or cancelled in the last three days in done recently` passes (vitest).
- [x] 2.6 `should say the day something ended as today, yesterday or on its ordinal date` passes (vitest).
- [x] 2.7 `should say the day a task done before today ended` passes (vitest).
- [x] 2.8 `should show the cost of a task done recently, as the archive does` passes (vitest).
- [x] 2.9 `should list each archived task with what it took and cost` passes (vitest).
- [x] 2.10 `should name the cost of a row under the pointer and leave its agent time out` passes (vitest).
- [x] 2.11 `should write a row's title as the board does, its number muted` passes (vitest).
- [x] 2.12 `should head the archive with its title only` and `should show the last 30 days` pass (vitest).
- [x] 2.13 `should group the last two weeks by day and older tasks by month` passes (vitest).
- [x] 2.14 `should head each group with its count and cost` passes (vitest).
- [x] 2.15 `should open an archived task from its title` and `should open an archived task from its title with the keyboard` pass (vitest).
- [x] 2.16 `should say the archive is empty` passes (vitest).

## 3. Infrastructure adapters (TDD)

None: no adapter changes.

## 4. Verification

- [x] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui` passes.
- [x] 4.2 `scripts/run-tests.sh --e2e` passes (`archive.spec.js` and the board specs name "Done recently").
- [x] 4.3 Manual (agent): with `npm run dev:fake`, the Playwright browser shows Done recently with tasks of today, yesterday and 2 days ago ("Merged yesterday at …", "Cancelled on Dec 6th at …"), and the Archive with day groups, no column headings and no agent time.
- [ ] 4.4 Manual (human): the Archive and Done recently in the Tauri window look alike.

## Workflow follow-up

- Sync the delta specs into `openspec/specs/` and fix the `desktop-archive` Purpose ("before today").
