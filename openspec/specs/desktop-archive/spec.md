# desktop-archive Specification

## Purpose
The Archive screen of the desktop app: the project's tasks closed or cancelled more than 7 days ago, to search, filter, page through and reopen read-only.

## Requirements

### Requirement: Archive screen frame
The Archive screen SHALL show, for the project on screen, the same top bar as the board (see `desktop-board`, "Top bar"): the project menu, a divider, the "Board" and "Archive" tabs, "Settings" and "+ New task", with "Archive" the current tab (`aria-current="page"`) and the "Board" tab carrying the amber badge with the number of tasks in Needs you for the project on screen (none at 0). Choosing another project in the menu SHALL show that project's Archive; the "Board" tab SHALL go back to the board. The top bar SHALL NOT show a "‹ Board" button, nor the Archive's heading. At the top of the main column, in the style of the board's section headings, the screen SHALL show the heading "Archive" with no hint. Below come the archived tasks, and on the right an aside with "Last 30 days" and "Where the money went", and no "How it works" note.

#### Scenario: Open and go back
- **WHEN** the user clicks "Archive" in the board's top bar, then the "Board" tab
- **THEN** the Archive screen with its heading is shown, then the board again

#### Scenario: Shared top bar
- **WHEN** the Archive of a project with 3 tasks in Needs you is shown
- **THEN** its top bar shows the project menu, the "Board" tab with the badge "3", the "Archive" tab marked as the current page, "Settings" and "+ New task", in that order, and no "‹ Board" button

#### Scenario: Board link in the heading
- **WHEN** the Archive is shown
- **THEN** its heading reads "Archive" alone, with no hint and no link to the board

#### Scenario: Another project
- **WHEN** the user picks project `web` in the Archive's project menu
- **THEN** the Archive of `web` is shown

#### Scenario: No copy offered
- **WHEN** the Archive is shown
- **THEN** the aside shows no "How it works" note

### Requirement: Archive done rows
The archived tasks SHALL be a list named "Archived tasks", with no column headings, one row per task as Done recently's (see `desktop-board-sections`, "Done recently rows" and "Ended text"), the badge "Cancelled" for a cancelled task and "Closed" otherwise. A row SHALL NOT show the agent time. The title SHALL open the task screen, read-only (see `desktop-task-screen`); a click elsewhere on the row SHALL NOT.

#### Scenario: Merged row
- **WHEN** task #12 "Pin todos" merged with pull request 41 on 3 Dec at 12:00, after 11400 agent seconds costing $31.20
- **THEN** its row shows "Closed", "#12 Pin todos", "$31.20", "✓ Merged on Dec 3rd at 12:00" and "PR ↗", and no "3 h 10 m"

#### Scenario: Cancelled row with no cost
- **WHEN** task #7 "Remote sync", cancelled from the backlog on 18 Nov at 12:00, is listed
- **THEN** its row shows "Cancelled", "#7 Remote sync", an empty cost, "✕ Cancelled on Nov 18th at 12:00" and no pull request button

#### Scenario: Title as the board's
- **WHEN** task #12 "Pin todos" is listed
- **THEN** "#12" is muted, the title is not bold, and it is underlined under the pointer

#### Scenario: Open from the title
- **WHEN** the user clicks the title, or tabs to it and presses Enter
- **THEN** the task screen of that task opens, read-only

#### Scenario: Open the pull request only
- **WHEN** the user clicks a row's "PR ↗" button
- **THEN** the pull request opens outside the app and the Archive stays on screen

### Requirement: Archive day groups
Under "Newest first", rows SHALL be grouped by the local day they were closed for the last 14 days, today included, each named "<Wkd>, <Mon> <ordinal>" ("Fri, Dec 4th"); older rows SHALL be grouped by month, "<Month>" in the current year ("November") and "<Month> <year>" before ("October 2025"); newest first. Each group header SHALL read "<name> · <n> task(s) · $<cost>", the cost summed in whole dollars. Empty groups SHALL NOT be shown.

#### Scenario: Days then months
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 6 Dec costing $31.20, 2 Dec costing $18.75, 20 Nov costing $6.30 and 20 Oct 2025 costing $1.10
- **THEN** the group headers are "Sun, Dec 6th · 1 task · $31", "Wed, Dec 2nd · 1 task · $19", "November · 1 task · $6" and "October 2025 · 1 task · $1"

#### Scenario: Several tasks on a day
- **WHEN** two tasks were closed on Sunday 6 Dec 2026
- **THEN** both are under "Sun, Dec 6th · 2 tasks · $<cost>"

#### Scenario: Edge of the 14 days
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 26 Nov and 25 Nov
- **THEN** the first is under "Thu, Nov 26th" and the second under "November"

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
A "Sort" control SHALL offer "Newest first" (selected at first), "Most expensive" and "Longest", with the look of the app's compact buttons and a chevron. Choosing one SHALL ask the factory from the first page with its `sort` (`newest`, `cost`, `longest`), keeping the search and the chip. Under "Most expensive" and "Longest" the rows SHALL be one list in the factory's order, with no group headers.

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
With no archived task and no search, the screen SHALL say "No archived tasks yet. Tasks closed or cancelled more than 3 days ago show here." A failed read SHALL show "Could not read the archive: <message>" and keep the top bar and the aside.

#### Scenario: Empty
- **WHEN** the project has no archived task
- **THEN** the screen says "No archived tasks yet. Tasks closed or cancelled more than 3 days ago show here."

#### Scenario: Failed read
- **WHEN** the factory refuses the archived list with "boom"
- **THEN** the screen says "Could not read the archive: boom" and the aside is still shown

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
