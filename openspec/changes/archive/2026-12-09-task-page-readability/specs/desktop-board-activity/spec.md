## MODIFIED Requirements

### Requirement: Activity column
Next to the sections, under the Claude usage widget, the board SHALL show a region "Activity" headed "Activity" with the muted "today", listing the project's activity newest first, one compact row per entry on one line: its day and time ("9 Dec 10:14"), the task's "#<number>" (left out while it has none) in the link colour, weight 600 and a fixed width so the events line up, then what happened (see "What an activity row says"), cut with "…" to the line. A row SHALL NOT show the task's title; the title (its slug when it has none) SHALL be the row's tooltip. Each row SHALL be one button that opens the task screen of its task, reachable with the keyboard and opened with Enter; its accessible name is its visible text. While hovered, a row SHALL show the ground colour with radius 6 and a "›" on its right. The full notes live on the task screen, not in the row. The task screen SHALL show its activity in the same rows (see `desktop-task-activity`).

#### Scenario: Rows
- **WHEN** on 9 December at 12:20 the factory moved "Traceability" (#12) from ready to build to building and at 12:41 a run of "Attachments" (#14) failed with "exit 1" in building
- **THEN** the column lists "9 Dec 12:41 #14" and "Couldn't run" with a "Building" badge, then "9 Dec 12:20 #12" with a "Ready to build" badge, "→" and a "Building" badge, and no row shows "exit 1", "Attachments" or "Traceability"

#### Scenario: Title as tooltip
- **WHEN** the user hovers the row of task #14 "Attachments"
- **THEN** its tooltip reads "Attachments"

#### Scenario: Open the task
- **WHEN** the user clicks an activity row of task `attachments`
- **THEN** the task screen of `attachments` opens

#### Scenario: Open with the keyboard
- **WHEN** the user tabs to an activity row of task `attachments` and presses Enter
- **THEN** the task screen of `attachments` opens

#### Scenario: Long note
- **WHEN** an entry is a plan gap reported in verification whose note is 900 characters long
- **THEN** its row is one line reading "Found a gap in the plan", and no part of the note is shown
