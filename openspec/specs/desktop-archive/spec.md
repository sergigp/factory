# desktop-archive Specification

## Purpose
The Archive screen of the desktop app: the project's tasks closed or cancelled before today, to search, filter, page through and reopen read-only.

## Requirements

### Requirement: Archive screen frame
The Archive screen SHALL show, for the project on screen, a top bar with a "‹ Board" button that goes back to the board and the heading "Archive"; the archived tasks in the middle; and on the right a "How it works" note: "Tasks closed or cancelled before today move here by themselves. Nothing is deleted: open a task to read its plan, activity and logs. A cancelled task can be copied into a new one."

#### Scenario: Open and go back
- **WHEN** the user clicks "Archive" in the board's top bar, then "‹ Board"
- **THEN** the Archive screen with its heading and "How it works" note is shown, then the board again

### Requirement: Archive rows
Each archived task SHALL be one row: its number and title as the board shows titles, as a button that opens the task screen; its outcome ("merged", "cancelled", or "PR closed"); its pull request as a "PR #<n> ↗" link (see `desktop-board-sections`) when it has one; and the local date it was closed ("28 Nov", with the year when not this year).

#### Scenario: Merged row
- **WHEN** task #12 "Pin todos" merged with pull request 41 on 28 Nov this year
- **THEN** its row shows "#12 Pin todos", "merged", "PR #41 ↗" and "28 Nov"

#### Scenario: Open a row
- **WHEN** the user clicks a row's title
- **THEN** the task screen of that task opens, read-only (see `desktop-task-screen`)

### Requirement: Archive groups
Rows SHALL be grouped, in order, by the local date they were closed: "This week" (since Monday), "Last week", then one group per month named "<Month> <year>" ("October 2026"), newest first. Each group header SHALL show how many of its tasks are listed. Empty groups SHALL NOT be shown.

#### Scenario: Three groups
- **WHEN** on Wednesday 9 Dec 2026 tasks were closed on 8 Dec, 2 Dec and 20 Oct
- **THEN** the groups are "This week" (1), "Last week" (1) and "October 2026" (1)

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
A "Sort" control SHALL offer "Newest first" only, selected: rows are listed newest closed first.

#### Scenario: Sort
- **WHEN** the Archive is open
- **THEN** "Sort" shows "Newest first" and no other choice

### Requirement: Load older tasks
While the factory says there is `more`, a "Load older tasks" button SHALL read the next page (offset = rows listed, same search and outcome) and add its rows below, regrouped. It SHALL be disabled while reading and hidden once there is no more.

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
