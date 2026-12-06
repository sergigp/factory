# desktop-board-activity Specification

## Purpose
The board's Activity column: what happened in the project on screen, newest first, filtered by kind and read page by page, next to the sections.

## Requirements

### Requirement: Activity column
Next to the sections, under the Claude usage widget, the board SHALL show a region "Activity" headed "Activity" with the muted "today", listing the project's activity newest first, one compact row per entry of at most two lines: on the first, its time of day, the task's "#<number>" (left out while it has none) and its title in regular weight (its slug when it has none), cut with "…" to one line; on the second, the entry's phase as a phase badge (see `desktop-board-sections`, "Phase badge") and a short text (see "What an activity row says"), cut with "…" to one line. Each row SHALL be one button that opens the task screen of its task; its accessible name is its visible text. The full notes live on the task screen, not in the row.

#### Scenario: Rows
- **WHEN** at 12:20 the factory moved "Traceability" (#12) to building and at 12:41 a run of "Attachments" (#14) failed with "exit 1" in building
- **THEN** the column lists "12:41 #14 Attachments" over a "Building" badge and "Run failed: exit 1", then "12:20 #12 Traceability" over a "Building" badge and "Moved here"

#### Scenario: Open the task
- **WHEN** the user clicks an activity row of task `attachments`
- **THEN** the task screen of `attachments` opens

#### Scenario: Long note
- **WHEN** an entry is a plan gap reported in verification whose note is 900 characters long
- **THEN** its row is two lines, the second reading "Found a gap in the plan", and no part of the note is shown

### Requirement: Activity follows the factory
The Activity column SHALL be read when the board opens and again whenever the factory changes. It SHALL say "No activity yet." when the project has none, and "Could not read the activity: <message>" when it cannot be read.

#### Scenario: Live
- **WHEN** a task moves while the board is on screen
- **THEN** its entry appears on top without a reload

#### Scenario: No activity
- **WHEN** the project's activity is empty
- **THEN** the column says "No activity yet."

#### Scenario: Unreadable
- **WHEN** the activity cannot be read
- **THEN** the column says "Could not read the activity: <message>"

### Requirement: What an activity row says
A row's badge SHALL be the entry's phase: the phase moved to for a history entry, the session's, gate's or run's phase otherwise. Its short text SHALL be, with no history note shown:
- a history entry that changes phase: "Moved here"; to closed: "Closed"; to cancelled: "Cancelled";
- `needs-human`: "<n> questions for you" ("1 question for you") when its note starts "<n> question(s)", "<n> findings need your decision" ("1 finding needs your decision") when it starts "<n> finding(s) need a decision", else "Stopped for you";
- `reported plan-gap`: "Found a gap in the plan"; `plan-gap`: "Back for a gap in the plan"; `round cap reached`: "Too many rounds: stopped for you"; `gate failed`: "Checks failed";
- another history entry: its sentence as the task's Activity tab says it with no note, without its final ".";
- an agent session: "Agent started"; a gate: "Checks passed" or "Checks failed"; a failed run: "Run failed: <message>".

#### Scenario: Gate failed
- **WHEN** an entry is a gate in verification that failed
- **THEN** its row shows a "Verification" badge and "Checks failed"

#### Scenario: Findings waiting
- **WHEN** an entry is a `needs-human` history entry in verification noted "7 finding(s) need a decision: factory finding list board-redesign"
- **THEN** its row shows a "Verification" badge and "7 findings need your decision"

#### Scenario: Questions waiting
- **WHEN** an entry is a `needs-human` history entry in planning noted "2 question(s): factory question list add-due-dates --open"
- **THEN** its row shows a "Planning" badge and "2 questions for you"

#### Scenario: Stopped for you
- **WHEN** an entry is a `needs-human` history entry in planning noted "the planner has questions"
- **THEN** its row shows a "Planning" badge and "Stopped for you"

### Requirement: Activity filters
The column SHALL offer the filters "All", "Needs you", "Phase moves" and "Failures" as buttons, the chosen one pressed (`aria-pressed`), "All" at first. A pressed filter SHALL differ from the others only in its background and text colour, never in font weight or size, and the four SHALL fit on one line at the sidebar's width whichever is pressed. "Needs you" SHALL keep the history entries that left the task waiting on the human (`needs-human`, `round cap reached`, a plan gap, a move to ready to build); "Phase moves" every history entry; "Failures" the failed runs and the gates that failed.

#### Scenario: Failures
- **WHEN** the activity holds a failed run, a failed gate, a passed gate and a history entry, and the user presses "Failures"
- **THEN** only the failed run and the failed gate are listed and "Failures" is pressed

#### Scenario: Needs you
- **WHEN** the user presses "Needs you"
- **THEN** only `needs-human`, `round cap reached`, plan gap entries and moves to ready to build are listed

#### Scenario: One line
- **WHEN** the board is 1440 px wide and the user presses "Phase moves"
- **THEN** the four filters are still on one line

### Requirement: Earlier activity
The column SHALL read the activity 30 entries at a time and offer "Earlier activity ▸" while the last page read was full and added at least one entry not shown yet. The next page SHALL be read with `before` set to one millisecond after the oldest entry shown, so that entries sharing the oldest entry's time are read again rather than skipped; an entry read twice SHALL be shown once. New entries SHALL be added below. Filters SHALL apply to every entry read.

#### Scenario: Next page
- **WHEN** the project has 45 entries and the user clicks "Earlier activity ▸"
- **THEN** the app reads 30 entries before the oldest shown, the column lists all 45, and "Earlier activity ▸" is gone

#### Scenario: Entries sharing the oldest time
- **WHEN** the first page ends with an entry at 10:00:00.000 and two more entries of the project, not shown yet, are also at 10:00:00.000, and the user clicks "Earlier activity ▸"
- **THEN** the app reads with `before` = 10:00:00.001, the column lists both entries, and no entry appears twice

### Requirement: Activity under the sections on a narrow window
The sidebar SHALL be 400 px wide on the right of the sections; on a window narrower than 1100 px it SHALL move under the sections, which then take the full width.

#### Scenario: Narrow window
- **WHEN** the window is 1000 px wide
- **THEN** the Claude usage and Activity regions are below the Done today section and the sections span the window's width
