## MODIFIED Requirements

### Requirement: Archive screen frame
The Archive screen SHALL show, for the project on screen, a top bar with a "‹ Board" button that goes back to the board, the heading "Archive" and the hint "tasks closed or cancelled before today", then on the right the project menu, "Archive", "Settings" and "New task" as the board's top bar has them (choosing another project shows that project's Archive); the archived tasks in the middle; and on the right an aside with "Last 30 days", "Where the money went" and a "How it works" note: "Tasks move here the day after they're closed or cancelled. Open one to read its request, plan, decisions and cost. A cancelled task can be copied into a new one."

#### Scenario: Open and go back
- **WHEN** the user clicks "Archive" in the board's top bar, then "‹ Board"
- **THEN** the Archive screen with its heading, its hint and the "How it works" note is shown, then the board again

#### Scenario: Another project
- **WHEN** the user picks project `web` in the Archive's project menu
- **THEN** the Archive of `web` is shown

### Requirement: Archive rows
The archived tasks SHALL be a table with the columns Task, Outcome, PR, Took, Cost and Closed. Each task SHALL be one row: its number and title as the board shows titles, as a button that opens the task screen; its outcome ("✓ Merged", "✕ Cancelled" or "✕ PR closed"); its pull request as a "PR #<n> ↗" link (see `desktop-board-sections`) when it has one, "—" otherwise; its agent time ("<1 m" under a minute, "40 m", "3 h 10 m", "4 h 05 m"; "—" for none); its cost ("$31.20"); and the local day it was closed: "Thu 4 Dec" in This week and Last week, "18 Nov" before, with the year when not this year.

#### Scenario: Merged row
- **WHEN** task #12 "Pin todos" merged with pull request 41 on Thursday 3 Dec this week, after 11400 agent seconds costing $31.20
- **THEN** its row shows "#12 Pin todos", "✓ Merged", "PR #41 ↗", "3 h 10 m", "$31.20" and "Thu 3 Dec"

#### Scenario: Cancelled row with no agent
- **WHEN** a task cancelled from the backlog on 18 Nov this year is listed
- **THEN** its row shows "✕ Cancelled", "—" for PR and Took, "$0.00" and "18 Nov"

#### Scenario: Open a row
- **WHEN** the user clicks a row's title
- **THEN** the task screen of that task opens, read-only (see `desktop-task-screen`)

### Requirement: Archive groups
Under "Newest first", rows SHALL be grouped, in order, by the local date they were closed: "This week" (since Monday), "Last week", then one group per month named "<Month>" in the current year ("November") and "<Month> <year>" before ("October 2025"), newest first. Each group header SHALL read "<name> · <n> task(s) · $<cost>": how many of its tasks are listed and their summed cost in whole dollars. Empty groups SHALL NOT be shown.

#### Scenario: Three groups
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 8 Dec costing $31.20, 2 Dec costing $18.75 and $6.30, and 20 Oct 2025 costing $1.10
- **THEN** the group headers are "This week · 1 task · $31", "Last week · 2 tasks · $25" and "October 2025 · 1 task · $1"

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

## ADDED Requirements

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
Below the tiles, "Where the money went" SHALL show a bar split by phase in proportion to `cost_by_phase`, in pipeline order (Planning, Building, Verification, Publishing, Review), each part in its phase's colour, and a legend "<Phase> <n>%" per phase, the share rounded to a whole percent. Phases that cost nothing SHALL be left out of both. With nothing spent it SHALL say "Nothing spent in the last 30 days." instead.

#### Scenario: Four phases
- **WHEN** `cost_by_phase` is planning 215.4, building 466.5, verification 143.6, publishing 71.8, review 0
- **THEN** the legend reads "Planning 24%", "Building 52%", "Verification 16%", "Publishing 8%", with no Review

#### Scenario: Nothing spent
- **WHEN** `spent_usd` is 0
- **THEN** "Where the money went" says "Nothing spent in the last 30 days." and shows no bar
