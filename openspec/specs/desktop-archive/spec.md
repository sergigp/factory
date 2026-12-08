# desktop-archive Specification

## Purpose
The Archive screen of the desktop app: the project's tasks closed or cancelled before today, to search, filter, page through and reopen read-only.

## Requirements

### Requirement: Archive screen frame
The Archive screen SHALL show, for the project on screen, the same top bar as the board (see `desktop-board`, "Top bar"): the project menu, a divider, the "Board" and "Archive" tabs, "Settings" and "+ New task", with "Archive" the current tab (`aria-current="page"`) and the "Board" tab carrying the amber badge with the number of tasks in Needs you for the project on screen (none at 0). Choosing another project in the menu SHALL show that project's Archive; the "Board" tab SHALL go back to the board. The top bar SHALL NOT show a "‹ Board" button, nor the Archive's heading or hint. At the top of the main column, in the style of the board's section headings, the screen SHALL show the heading "Archive" followed by the muted hint "tasks closed or cancelled before today · today's are on the board", where "board" is a link that goes to the board. Below come the archived tasks, and on the right an aside with "Last 30 days", "Where the money went" and a "How it works" note: "Tasks move here the day after they're closed or cancelled. Open one to read its request, plan, decisions and cost."

#### Scenario: Open and go back
- **WHEN** the user clicks "Archive" in the board's top bar, then the "Board" tab
- **THEN** the Archive screen with its heading, its hint and the "How it works" note is shown, then the board again

#### Scenario: Shared top bar
- **WHEN** the Archive of a project with 3 tasks in Needs you is shown
- **THEN** its top bar shows the project menu, the "Board" tab with the badge "3", the "Archive" tab marked as the current page, "Settings" and "+ New task", in that order, and no "‹ Board" button

#### Scenario: Board link in the heading
- **WHEN** the user clicks "board" in the heading's hint
- **THEN** the board is shown

#### Scenario: Another project
- **WHEN** the user picks project `web` in the Archive's project menu
- **THEN** the Archive of `web` is shown

#### Scenario: No copy offered
- **WHEN** the Archive is shown
- **THEN** the "How it works" note does not mention copying a cancelled task

### Requirement: Archive rows
The archived tasks SHALL be a table with the columns Task, Outcome, PR, Agent time, Cost, Closed and a last narrow column with no name. The "Agent time" header SHALL have the tooltip "Time agents spent on the task". Every column but Task SHALL have a fixed width, so that the columns line up across groups. Each task SHALL be one row: its number and title as the board shows titles, muted for a cancelled task; its outcome ("✓ Merged", "✕ Cancelled" or "✕ PR closed"); its pull request as the board's "PR ↗" button (see `desktop-board-sections`, "Pull request links") when it has one, "—" otherwise; its agent time ("<1 m" under a minute, "40 m", "3 h 10 m", "4 h 05 m"; "—" for none); its cost ("$31.20"); the local day it was closed: "Thu 4 Dec" in Yesterday, This week and Last week, "18 Nov" before, with the year when not this year; and, while the row is hovered, a "›" in the last column. A click anywhere on a row SHALL open the task screen of its task, read-only (see `desktop-task-screen`); the row SHALL be reachable with Tab and Enter on it SHALL open the task the same way. A hovered row SHALL show the ground colour. A click on, or Enter on, the "PR ↗" button SHALL open only the pull request, not the task.

#### Scenario: Merged row
- **WHEN** task #12 "Pin todos" merged with pull request 41 on Thursday 3 Dec this week, after 11400 agent seconds costing $31.20
- **THEN** its row shows "#12 Pin todos", "✓ Merged", "PR ↗", "3 h 10 m", "$31.20" and "Thu 3 Dec"

#### Scenario: Cancelled row with no agent
- **WHEN** a task cancelled from the backlog on 18 Nov this year is listed
- **THEN** its row shows its title in muted text, "✕ Cancelled", "—" for PR and Agent time, "$0.00" and "18 Nov"

#### Scenario: Agent time header
- **WHEN** the Archive lists a task
- **THEN** the column headers read Task, Outcome, PR, Agent time, Cost, Closed and an empty last one, and "Agent time" is described as "Time agents spent on the task"

#### Scenario: Open a row
- **WHEN** the user clicks a row anywhere outside its "PR ↗" button
- **THEN** the task screen of that task opens, read-only (see `desktop-task-screen`)

#### Scenario: Open a row with the keyboard
- **WHEN** the user tabs to a row and presses Enter
- **THEN** the task screen of that task opens

#### Scenario: Open the pull request only
- **WHEN** the user clicks a row's "PR ↗" button
- **THEN** the pull request opens outside the app and the Archive stays on screen

### Requirement: Archive groups
Under "Newest first", rows SHALL be grouped, in order, by the local date they were closed: "Yesterday" (the calendar day before today), "This week" (the days since Monday of the current week, yesterday excepted), "Last week" (yesterday excepted), then one group per month named "<Month>" in the current year ("November") and "<Month> <year>" before ("October 2025"), newest first. Each group header SHALL read "<name> · <n> task(s) · $<cost>": how many of its tasks are listed and their summed cost in whole dollars. Empty groups SHALL NOT be shown.

#### Scenario: Three groups
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 8 Dec costing $31.20, 2 Dec costing $18.75 and $6.30, and 20 Oct 2025 costing $1.10
- **THEN** the group headers are "Yesterday · 1 task · $31", "Last week · 2 tasks · $25" and "October 2025 · 1 task · $1"

#### Scenario: Four groups
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 8 Dec costing $31.20, 7 Dec costing $4.00, 2 Dec costing $18.75 and $6.30, and 20 Oct 2025 costing $1.10
- **THEN** the group headers are "Yesterday · 1 task · $31", "This week · 1 task · $4", "Last week · 2 tasks · $25" and "October 2025 · 1 task · $1"

#### Scenario: Yesterday was last week
- **WHEN** on Monday 7 Dec 2026 tasks were closed on Sunday 6 Dec and Friday 4 Dec
- **THEN** the group headers are "Yesterday · 1 task · $<cost>" and "Last week · 1 task · $<cost>", with no "This week"

#### Scenario: Only yesterday this week
- **WHEN** on Tuesday 8 Dec 2026 the only task closed this week was closed on Monday 7 Dec
- **THEN** it is under "Yesterday" and no "This week" group is shown

### Requirement: Archive search
A search box labelled "Search the archive" SHALL ask the factory for the archived tasks whose title or request contains what is typed, from the first page, and list only those. Clearing it SHALL list every archived task again.

#### Scenario: Search
- **WHEN** the user types "sync"
- **THEN** the factory is asked with `search` "sync" and offset 0, and only the matching tasks are listed

#### Scenario: Nothing matches
- **WHEN** no archived task matches "zzz"
- **THEN** the screen says "No archived task matches “zzz”."

### Requirement: Archive filter chips
Chips "All <n>", "Merged <n>" and "Cancelled <n>" SHALL filter the rows, exactly one pressed, "All" at first; their counts SHALL be the factory's `counts.all`, `counts.merged` and `counts.cancelled` for the current search. Pressing one SHALL ask from the first page with its `outcome` (none for All).

#### Scenario: Cancelled only
- **WHEN** the archive holds 9 merged and 3 cancelled tasks and the user presses "Cancelled 3"
- **THEN** the factory is asked with `outcome` `cancelled`, only cancelled rows are listed, and the chips still read "All 12", "Merged 9", "Cancelled 3"

### Requirement: Archive sort
A "Sort" control SHALL offer "Newest first" (selected at first), "Most expensive" and "Longest". Choosing one SHALL ask the factory from the first page with its `sort` (`newest`, `cost`, `longest`), keeping the search and the chip. Under "Most expensive" and "Longest" the rows SHALL be one list in the factory's order, with no group headers.

#### Scenario: Sort
- **WHEN** the Archive is open
- **THEN** "Sort" shows "Newest first", with "Most expensive" and "Longest" to choose

#### Scenario: Most expensive
- **WHEN** the user chooses "Most expensive"
- **THEN** the factory is asked with `sort` `cost` and offset 0, and the rows are listed most expensive first with no group header

#### Scenario: Back to newest
- **WHEN** the user chooses "Newest first" again
- **THEN** the factory is asked with `sort` `newest` and the group headers are back

### Requirement: Load older tasks
While the factory says there is `more`, a "Load older tasks" button SHALL read the next page (offset = rows listed, same search, outcome and sort) and add its rows below, regrouped under "Newest first". It SHALL be disabled while reading and hidden once there is no more.

#### Scenario: Second page
- **WHEN** 60 tasks are archived and the user clicks "Load older tasks"
- **THEN** the factory is asked with offset 50, 60 rows are listed and the button is gone

### Requirement: Empty and failed archive
With no archived task and no search, the screen SHALL say "No archived tasks yet. Tasks closed or cancelled before today show here." A failed read SHALL show "Could not read the archive: <message>" and keep the top bar and the note.

#### Scenario: Empty
- **WHEN** the project has no archived task
- **THEN** the screen says "No archived tasks yet. Tasks closed or cancelled before today show here."

#### Scenario: Failed read
- **WHEN** the factory refuses the archived list with "boom"
- **THEN** the screen says "Could not read the archive: boom"

### Requirement: Last 30 days
The aside's "Last 30 days" SHALL show four tiles from the project's archive stats (see `task-lifecycle`), read when the Archive opens: "<n>" "tasks merged", "$<n>" "spent", the median agent time as rows say it ("2 h 40 m") "median agent time", and "$<n>" "median per task"; dollars whole, rounded, with thousands separators ("$1,204"). A null median SHALL show "—".

#### Scenario: Stats shown
- **WHEN** the stats are `tasks_merged` 34, `spent_usd` 897.4, `median_agent_seconds` 9600 and `median_cost_usd` 26.2
- **THEN** the tiles read "34 tasks merged", "$897 spent", "2 h 40 m median agent time" and "$26 median per task"

#### Scenario: Nothing ended
- **WHEN** no task ended in the last 30 days
- **THEN** the tiles read "0 tasks merged", "$0 spent", "— median agent time" and "— median per task"

#### Scenario: Stats not read
- **WHEN** the factory refuses the stats with "boom"
- **THEN** the aside says "Could not read the last 30 days: boom" and the archived tasks are still listed

### Requirement: Where the money went
Below the tiles, "Where the money went" SHALL show a bar split by phase in proportion to `cost_by_phase`, in pipeline order (Planning, Building, Verification, Publishing, Review), each part in its phase's colour, and a legend entry per phase: a small square in the phase's colour, the phase's name, then its share rounded to a whole percent in muted text ("Planning 24%"). Phases whose share rounds to 0% SHALL be left out of both the bar and the legend. With nothing spent it SHALL say "Nothing spent in the last 30 days." instead.

#### Scenario: Four phases
- **WHEN** `cost_by_phase` is planning 215.4, building 466.5, verification 143.6, publishing 71.8, review 0
- **THEN** the legend reads "Planning 24%", "Building 52%", "Verification 16%", "Publishing 8%", with no Review

#### Scenario: A share under half a percent
- **WHEN** `cost_by_phase` is planning 100, building 299, review 1
- **THEN** the legend reads "Planning 25%", "Building 75%", with no Review, and the bar has two parts

#### Scenario: Nothing spent
- **WHEN** `spent_usd` is 0
- **THEN** "Where the money went" says "Nothing spent in the last 30 days." and shows no bar
