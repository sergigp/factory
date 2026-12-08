## Review

- Polishes the Archive to `archive-design.png`: e.g. on Monday 7 Dec a task closed Sunday shows under "Yesterday · 1 task · $18", the whole row opens it, and the top bar is the board's with "Archive" current and "Board 3".
- One `TopBar` for both screens, told which tab is current (`screen: "board" | "archive"`), not a second archive bar; `TopBarLinks` is deleted.
- The Archive computes its Board badge with the board's own `boardSections(…).needsYou.length`, so both screens count alike; `App` now passes the current `project` to `ArchiveScreen`.
- Rows are focusable `<tr tabIndex=0>` with click and Enter handlers, and the title is plain text, not a button inside a focusable row (two tab stops per row); a click or Enter from inside a link or button of the row (the PR button) is left to it.
- The › is drawn by CSS on the last cell while hovered, not text in the cell, so cell texts stay as they are.
- Phases whose share rounds to 0% are left out of the bar too, not only the legend, so bar and legend always match.
- New token `--radius-xs: 2px` for the legend square (the token test forbids a raw radius); cancelled titles use `--text-muted`, no new colour.
- Changed types: `TopBar` and `BoardTabs` props, `TableColumn` (`width`, `hint`), `TableRow` (`onOpen`, `muted`), `SectionHeader.hint` (`ReactNode`); removed `TopBarLinks`.
- Storage, HTTP API and CLI: none.
- Out of scope: the board, the task screen (it keeps "Copy into a new task"), search, filter and sort behaviour, new stats.
- Assumptions: column widths are taken from the design (Outcome 120px, PR 96px, Agent time 112px, Cost 88px, Closed 112px, › 32px) and checked by eye; the heading's "board" is a `TextLink`.
- Risks: Playwright's role names are substring and case-insensitive, so "Board" also matches the heading's "board" link: e2e steps scope the tab to the "Screens" navigation.
- Decided while building: the table keeps a `min-width` of 800px and scrolls below it, not a fixed layout that squeezes the Task column to nothing on a narrow window.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```tsx
// apps/desktop/src/board/TopBar.tsx
interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  needYou: number;
  scheduler: SchedulerStatus | undefined;
  /** The screen on show: its tab is the current one. */
  screen: "board" | "archive";
  onProject: (name: string) => void;
}
export function TopBar({ projects, project, needYou, scheduler, screen, onProject }: Props): JSX.Element;
```

```tsx
// apps/desktop/src/board/BoardTabs.tsx
export function BoardTabs({ needYou, current }: { needYou: number; current: "board" | "archive" }): JSX.Element;
```

```tsx
// apps/desktop/src/board/TopBarLinks.tsx: removed
```

```tsx
// apps/desktop/src/ui/GroupedTable.tsx
export interface TableColumn {
  readonly name: string;
  readonly align?: "start" | "end";
  /** Fixed width, a CSS length; the column without one takes the rest. */
  readonly width?: string;
  /** The header's tooltip. */
  readonly hint?: string;
}

export interface TableRow {
  readonly key: string;
  readonly cells: readonly ReactNode[];
  /** Opens what the row stands for: the row is focusable, a click or Enter on it calls this. */
  readonly onOpen?: () => void;
  /** Muted title, for a row that ended without its outcome. */
  readonly muted?: boolean;
}

export interface TableGroup {
  readonly key: string;
  readonly heading?: ReactNode;
  readonly rows: readonly TableRow[];
}
```

```tsx
// apps/desktop/src/ui/SectionHeader.tsx
export function SectionHeader({ title, hint, children }: { title: string; hint?: ReactNode; children?: ReactNode }): JSX.Element;
```

```tsx
// apps/desktop/src/archive/ArchiveScreen.tsx
export function ArchiveScreen({ projects, project, onProject }: { projects: ProjectBoard[]; project: ProjectBoard; onProject: (name: string) => void }): JSX.Element;
```

```ts
// apps/desktop/src/archive/archive-groups.ts (signature unchanged; headings now "Yesterday" | "This week" | "Last week" | "<Month>[ <year>]")
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[];
```

```css
/* apps/desktop/src/App.css, :root */
--radius-xs: 2px;
```

## Call Stack

Archive top bar:
- `App` → `ArchiveScreen({ projects, project, onProject: setProjectName })`
  - `boardSections(project.tasks, project.name, scheduler, now).needsYou.length` → `needYou`
  - `TopBar({ projects, project, needYou, scheduler, screen: "archive", onProject })` → `ProjectMenu`, `BoardTabs({ needYou, current: "archive" })`, Settings, `NewTaskButton`
  - "Board" tab → `app.go({ name: "board" })`
- `Board` → `TopBar({ …, screen: "board" })` → `BoardTabs({ needYou, current: "board" })`; "Archive" tab → `app.go({ name: "archive" })`

Page heading:
- `ArchiveScreen` → `SectionHeader({ title: "Archive", hint: <>tasks closed or cancelled before today · today's are on the <TextLink onClick={() => app.go({ name: "board" })}>board</TextLink></> })`

Open a row:
- `ArchiveScreen.row(task)` → `{ key, cells, muted: task.outcome === "cancelled", onOpen: () => app.go({ name: "task", slug: task.slug, from: "archive" }) }`
- `GroupedTable` `<tr tabIndex={0} onClick onKeyDown>`
  - click: `event.target.closest("a, button")` inside the row → ignored; else `row.onOpen()`
  - keydown Enter with `event.target === event.currentTarget` → `row.onOpen()`
  - PR button click → `openingOutside(app, url)` only

Groups:
- `archiveGroups(tasks, now)` → per task `headingOf(closed, now, yesterday, thisWeek, lastWeek)`: `localDay(closed) === yesterday` → "Yesterday"; `>= thisWeek` → "This week"; `>= lastWeek` → "Last week"; else month

Legend:
- `ArchiveAside` → `costShares(cost_by_phase)` (keeps `percent > 0`) → `CostBar({ shares })` → per share: swatch, label, muted `<n>%`

## Test Plan

1. Through the entry point (component tests, `apps/desktop/src/archive/ArchiveScreen.test.tsx`, through `renderApp`)
   - Shared top bar
     - `it("should show the board's top bar with the archive current")`: banner buttons in order: project menu, "Board", "Archive", "Settings", "New task"; "Archive" has `aria-current="page"`, "Board" has not; no "‹ Board" button and no heading in the banner.
     - `it("should badge the board tab with the tasks that need you on the archive")`: a project with tasks in Needs you shows "Board" with the badge count; none at 0.
     - `it("should go back to the board from the board tab")`: clicking the "Board" tab shows the board (sections), "Board" current.
     - `it("should show the archive of another project picked in the menu")`: picking yarrtube asks the archive of yarrtube and keeps the Archive on screen (replaces "should show the archive header like the board's").
   - Page heading
     - `it("should head the archive with what it holds and a link to the board")`: heading "Archive" in the main column with the hint "tasks closed or cancelled before today · today's are on the board".
     - `it("should go to the board from the heading's link")`: clicking "board" shows the board.
   - Groups
     - `it("should head each group with its count and cost")` (updated): on Wed 9 Dec with tasks on 8, 7, 2 Dec and 20 Oct 2025: "Yesterday · 1 task · $31", "This week · 1 task · $4", "Last week · 2 tasks · $25", "October 2025 · 1 task · $1".
   - Columns and rows
     - `it("should list each archived task with what it took and cost")` (updated): headers Task, Outcome, PR, Agent time, Cost, Closed, ""; rows with an empty last cell.
     - `it("should describe the agent time column")`: the "Agent time" header's accessible description is "Time agents spent on the task".
     - `it("should open an archived task from anywhere on its row")`: clicking the row's cost cell opens the task screen.
     - `it("should open an archived task from its row with the keyboard")`: tabbing to the row and pressing Enter opens the task screen.
     - `it("should open the pull request without opening the task")`: clicking "PR ↗" opens the URL through the fake shell and the Archive heading is still shown.
     - `it("should open an archived task and come back to the archive")` (updated): opens by clicking the row; "Archive" returns to the Archive.
   - Sidebar
     - `it("should show where the money went by phase")` (unchanged asserts).
     - `it("should leave out of the money a phase under half a percent")`: planning 100, building 299, review 1 → legend "Planning 25%", "Building 75%", bar of 2 parts.
     - `it("should show the last 30 days")` (updated): the note reads "Tasks move here the day after they're closed or cancelled. Open one to read its request, plan, decisions and cost."
   - Board (`apps/desktop/src/board/Board.test.tsx`): existing top bar tests keep passing unchanged with the shared `TopBar`.

3. Below the entry point
   - `apps/desktop/src/archive/archive-groups.test.ts` (supports Groups)
     - `it("should group by yesterday, this week, last week and month")` (replaces "should group by this week, last week and month").
     - `it("should put yesterday in its own group on a monday")`: on Mon 7 Dec, Sun 6 Dec → "Yesterday", Fri 4 Dec → "Last week", no "This week".
     - `it("should leave out this week if only yesterday is in it")`: on Tue 8 Dec, Mon 7 Dec → "Yesterday" only.
     - `it("should date a row of yesterday with its weekday")`.
   - `apps/desktop/src/archive/cost-shares.test.ts` (supports Sidebar)
     - `it("should leave out phases whose share rounds to zero")`.

4. End to end (`e2e-tests/tests/archive.spec.js`)
   - `an archived task leaves the board and opens read-only from the archive` (updated): the "Archive" tab of the "Screens" navigation is `aria-current="page"` on the Archive; the task opens by clicking its row; the way back uses the "Board" tab scoped to the "Screens" navigation.
