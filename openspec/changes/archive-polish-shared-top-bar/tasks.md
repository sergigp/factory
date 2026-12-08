## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, with trivial bodies: `TopBar` taking `screen` and `BoardTabs` taking `current` (Board passes `"board"`; the current tab still the Board for now); `TableColumn.width`/`hint` and `TableRow.onOpen`/`muted` accepted but not yet drawn; `SectionHeader.hint` as `ReactNode`; `ArchiveScreen` taking `project` (App passes it) and still rendering its old header; `--radius-xs: 2px` in `:root`. Keep `TopBarLinks` until the top bar task replaces it. Done when `scripts/run-tests.sh --web` passes with the existing tests unchanged.

## Behaviour

- [x] Shared top bar: `ArchiveScreen` renders `TopBar` with `screen: "archive"` and `needYou` from `boardSections(…).needsYou.length`; `BoardTabs` marks the `current` tab with `aria-current="page"` and makes the other one go to its screen; "‹ Board" button, bar heading and hint removed; delete `TopBarLinks.tsx`. Tests: `it("should show the board's top bar with the archive current")`, `it("should badge the board tab with the tasks that need you on the archive")`, `it("should go back to the board from the board tab")`, `it("should show the archive of another project picked in the menu")`; `Board.test.tsx` passes unchanged.
- [x] Page heading: `SectionHeader` "Archive" at the top of `archive-main` with the hint "tasks closed or cancelled before today · today's are on the " + `TextLink` "board" going to the board. Tests: `it("should head the archive with what it holds and a link to the board")`, `it("should go to the board from the heading's link")`.
- [x] Groups: "Yesterday" before "This week" in `archiveGroups`, yesterday taken out of This week and Last week; `closedDate` keeps the weekday for yesterday. Test: `it("should head each group with its count and cost")` (updated); supporting `it("should group by yesterday, this week, last week and month")`, `it("should put yesterday in its own group on a monday")`, `it("should leave out this week if only yesterday is in it")`, `it("should date a row of yesterday with its weekday")` (archive-groups.test.ts).
- [x] Columns and rows: COLUMNS Task, Outcome (120px), PR (96px), Agent time (112px, hint "Time agents spent on the task"), Cost (88px, end), Closed (112px, end), "" (32px); `GroupedTable` draws a `<colgroup>` with the widths, `table-layout: fixed`, the hint as the header's `title`; rows with `onOpen` are `<tr tabIndex={0}>` opening on click (unless from inside a link or button) and on Enter (only on the row itself), `--ground` on hover, a `:focus-visible` outline, and a "›" drawn by CSS in the last cell on hover; `muted` rows draw the title in `--text-muted`; the title cell is plain text (no button). Tests: `it("should list each archived task with what it took and cost")` (updated), `it("should describe the agent time column")`, `it("should open an archived task from anywhere on its row")`, `it("should open an archived task from its row with the keyboard")`, `it("should open the pull request without opening the task")`, `it("should open an archived task and come back to the archive")` (updated).
- [x] Sidebar: `costShares` keeps only shares with `percent > 0`; `CostBar` legend entry is an 8px square (`--space-2`, `--radius-xs`) in the phase colour, the name, then the percent in a muted span; "How it works" without "A cancelled task can be copied into a new one." Tests: `it("should leave out of the money a phase under half a percent")`, `it("should show the last 30 days")` (updated), `it("should show where the money went by phase")` (unchanged); supporting `it("should leave out phases whose share rounds to zero")` (cost-shares.test.ts).

## End to end

- [x] `e2e-tests/tests/archive.spec.js`, `an archived task leaves the board and opens read-only from the archive`: assert the "Archive" tab of `getByRole('navigation', { name: 'Screens' })` has `aria-current="page"`; open the task with `row.click()` in place of the title button; go back with the "Board" tab of the "Screens" navigation.

## Verification

- [x] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [x] Start `npm run dev:fake` in `apps/desktop` (give the fake sample archived tasks closed yesterday, earlier this week, last week, last month and one cancelled, if it has none) and drive it with the Playwright MCP browser at 1440px wide, on the Archive:
  - top bar: order project menu · divider · Board | Archive · ⚙ · + New task; "Archive" has `aria-current="page"`; "Board" shows the amber badge equal to the board's Needs you count; no "‹ Board"; screenshot.
  - heading "Archive" in the main column with the muted hint, "board" link goes to the board.
  - group headers in the order Yesterday, This week, Last week, months; no empty group.
  - `getComputedStyle(table).tableLayout` is `fixed`; the x of each column's cells is the same in every group; the last column is 32px.
  - hovering a row gives background `--ground` and a visible "›" in the last cell; Tab to a row and Enter opens the task screen; clicking "PR ↗" does not leave the Archive.
  - a cancelled row's title colour is `--text-muted`, its PR cell "—", its outcome "✕ Cancelled".
  - legend: each swatch 8×8 with radius 2px, the percent in `--text-muted`, no entry "0%"; "How it works" has no "copied"; screenshot of the whole screen.
