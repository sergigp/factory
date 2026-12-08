## Review

- The board keeps an ended task for 3 days, today included (`BOARD_DAYS = 3`), not a rolling 72 hours: it is counted on local days like the rest of the app.
- The server decides "archived" with its local midnight; the desktop's board section with the browser's. Same rule, two clocks, as before this change.
- One done row for Done recently and the Archive, not a table for the Archive: the Archive drops column headings, Agent time, Outcome and Closed columns, and the hover "›".
- The Archive's title opens the task, not the whole row, as on the board.
- Archive groups: a day each for the last 14 days, then months, not Yesterday / This week / Last week.
- No agent time in the rows; it stays in the Archive's totals and its "Longest" sort.
- New/changed types: `BOARD_DAYS` (Rust and TypeScript), `DoneRow` component, `boardStart`, `endedDay`, `endedText`, `weekdayMonthDay`; removed `GroupedTable`, `OutcomeBadge`.
- HTTP API, CLI or stored files: none; only which tasks `factory list`, `GET /tasks` and the archived list hold.
- Out of scope: the Archive's stats window (still 30 days from today).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan

Behaviour tests:
1. `it_should_archive_a_task_ended_before_the_last_three_days_only` (task): ended 2 days ago at midnight is not archived, a second before is.
2. `it_should_leave_archived_tasks_out_of_the_list` (core API): `factory list` keeps a task ended 2 days ago, leaves one ended 3 days ago out.
3. `it_should_leave_archived_tasks_out_of_the_board` (HTTP): `GET /tasks` leaves a task cancelled 3 days ago out.
4. `should start the board's days at the local midnight two days before today` (board-days).
5. `should take only the tasks closed or cancelled in the last three days in done recently` (board sections).
6. `should say the day something ended as today, yesterday or on its ordinal date` (time).
7. `should say the day a task done before today ended` (ended text): "✓ Merged yesterday at 15:30", "✕ Cancelled on Dec 6th at 09:05".
8. `should show the cost of a task done recently, as the archive does` (Done recently): cost, no agent time.
9. `should list each archived task with what it took and cost` (Archive): no column headings; rows phase, title, cost, ended text, PR.
10. `should name the cost of a row under the pointer and leave its agent time out` (Archive).
11. `should write a row's title as the board does, its number muted` (Archive).
12. `should head the archive with its title only` (Archive) and `should show the last 30 days` (no "How it works").
13. `should group the last two weeks by day and older tasks by month` (archive groups).
14. `should head each group with its count and cost` (Archive): day and month headers.
15. `should open an archived task from its title` and `... with the keyboard` (Archive).
16. `should say the archive is empty` (Archive): "Tasks closed or cancelled more than 3 days ago show here."
