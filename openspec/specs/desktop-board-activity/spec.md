# desktop-board-activity Specification

## Purpose
The board's Activity column: what happened in the project on screen, newest first, filtered by kind and read page by page, next to the sections.

## Requirements

### Requirement: Activity column
Next to the sections the board SHALL show a region "Activity" headed "Activity" with the muted "today", listing the project's activity newest first, one row per entry: its time of day, the task's title in bold (its slug when it has none), what happened, and the phase's name in the phase's colour.

#### Scenario: Rows
- **WHEN** at 12:20 the factory moved "Traceability" to building and at 12:41 a run of "Attachments" failed with "exit 1" in building
- **THEN** the column lists "12:41 Attachments run failed: exit 1 Building" then "12:20 Traceability moved to Building"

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
A row SHALL say: for a history entry that changes phase, "moved to" then the new phase, or "closed" or "cancelled" with no phase for those; for another history entry, its sentence as the task's Activity tab says it, without its final "."; for an agent session, "agent started" then its phase; for a gate, "checks passed in" or "checks failed in" then its phase; for a failed run, "run failed: <message>" then its phase.

#### Scenario: Gate failed
- **WHEN** an entry is a gate in verification that failed
- **THEN** its row says "checks failed in" then "Verification" in verification's colour

#### Scenario: Stopped for you
- **WHEN** an entry is a `needs-human` history entry in planning noted "the planner has questions"
- **THEN** its row says "Stopped for you: the planner has questions" then "Planning"

### Requirement: Activity filters
The column SHALL offer the filters "All", "Needs you", "Phase moves" and "Failures" as buttons, the chosen one pressed (`aria-pressed`), "All" at first. "Needs you" SHALL keep the history entries that left the task waiting on the human (`needs-human`, `round cap reached`, a plan gap, a move to ready to build); "Phase moves" every history entry; "Failures" the failed runs and the gates that failed.

#### Scenario: Failures
- **WHEN** the activity holds a failed run, a failed gate, a passed gate and a history entry, and the user presses "Failures"
- **THEN** only the failed run and the failed gate are listed and "Failures" is pressed

#### Scenario: Needs you
- **WHEN** the user presses "Needs you"
- **THEN** only `needs-human`, `round cap reached`, plan gap entries and moves to ready to build are listed

### Requirement: Earlier activity
The column SHALL read the activity 30 entries at a time and offer "Earlier activity ▸" while the last page read was full and added at least one entry not shown yet. The next page SHALL be read with `before` set to one millisecond after the oldest entry shown, so that entries sharing the oldest entry's time are read again rather than skipped; an entry read twice SHALL be shown once. New entries SHALL be added below. Filters SHALL apply to every entry read.

#### Scenario: Next page
- **WHEN** the project has 45 entries and the user clicks "Earlier activity ▸"
- **THEN** the app reads 30 entries before the oldest shown, the column lists all 45, and "Earlier activity ▸" is gone

#### Scenario: Entries sharing the oldest time
- **WHEN** the first page ends with an entry at 10:00:00.000 and two more entries of the project, not shown yet, are also at 10:00:00.000, and the user clicks "Earlier activity ▸"
- **THEN** the app reads with `before` = 10:00:00.001, the column lists both entries, and no entry appears twice

### Requirement: Activity under the sections on a narrow window
The Activity column SHALL be 360 px wide on the right of the sections; on a window narrower than 1100 px it SHALL move under the sections, which then take the full width.

#### Scenario: Narrow window
- **WHEN** the window is 1000 px wide
- **THEN** the Activity region is below the Done today section and the sections span the window's width
