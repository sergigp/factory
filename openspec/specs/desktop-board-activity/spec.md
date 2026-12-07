# desktop-board-activity Specification

## Purpose
The board's Activity column: what happened in the project on screen, newest first, filtered by kind and read page by page, next to the sections.

## Requirements

### Requirement: Activity column
Next to the sections, under the Claude usage widget, the board SHALL show a region "Activity" headed "Activity" with the muted "today", listing the project's activity newest first, one compact row per entry on one line: its time of day, the task's "#<number>" (left out while it has none) in the link colour, weight 600 and a fixed width so the events line up, then what happened (see "What an activity row says"), cut with "…" to the line. A row SHALL NOT show the task's title; the title (its slug when it has none) SHALL be the row's tooltip. Each row SHALL be one button that opens the task screen of its task, reachable with the keyboard and opened with Enter; its accessible name is its visible text. While hovered, a row SHALL show the ground colour with radius 6 and a "›" on its right. The full notes live on the task screen, not in the row.

#### Scenario: Rows
- **WHEN** at 12:20 the factory moved "Traceability" (#12) from ready to build to building and at 12:41 a run of "Attachments" (#14) failed with "exit 1" in building
- **THEN** the column lists "12:41 #14" with a "Building" badge and "run failed", then "12:20 #12" with a "Ready to build" badge, "→" and a "Building" badge, and no row shows "exit 1", "Attachments" or "Traceability"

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
- **THEN** its row is one line with a "Verification" badge and "plan gap", and no part of the note is shown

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
A row SHALL say what happened in a few words, never a note, a message, a count or a duration: the task screen has them.

A history entry whose `from` differs from its `to` SHALL be a phase move: the two phases as phase badges, "<From> → <To>", followed by a short grey note when its event says one: "merged" for `merged` and `merged outside`; "merge failed" for `merge failed`; "by you" for `approved`, `started`, `feedback`, `closed` and `cancelled`; "waits for you" for a `done` move to ready to build; "queued" for a `done` move to building, verification or publishing; no note otherwise.

Every other entry SHALL be its phase (a history entry's `from`) as a phase badge, then lower-case words:
- an agent session: "agent started"; a gate: "checks passed" or "checks failed"; a failed run: "run failed";
- `reported done`: "agent done"; `reported plan-gap`: "plan gap"; `round cap reached`: "too many rounds"; `gate failed`: "checks failed";
- `agent stalled`, by its details' `exit`: "agent crashed" (`failed`), "agent killed" (`killed`), "agent timed out" (`timed-out`), else "agent stalled";
- `needs-human`, by its details' `on`: "questions for you" (`questions`), "findings for you" (`findings`), "stopped for you" (`other`); an entry without details: "questions for you" when its note starts "<n> question(s)", "findings for you" when it starts "<n> finding(s) need a decision", else "stopped for you";
- `answered`: "you answered"; `decided`: "you decided"; `created`: "created"; `edited`: "edited"; `route auto`: "auto-merge"; `route human`: "needs a person"; `rebased`: "rebased"; `worktree missing`: "worktree missing"; `pull request closed`: "PR closed"; `comment <id> <outcome>`: "comment <outcome>"; `closed`: "closed"; `cancelled`: "cancelled";
- any other event: the event's name.

The words SHALL be in amber for what left the task waiting on the human (`needs-human`, `round cap reached`, `reported plan-gap`), in the failure red for failures (a failed run, a failed gate, `gate failed`, `agent stalled`, `worktree missing`, and the note of a `merge failed` move), and in the default text colour otherwise.

#### Scenario: Phase move
- **WHEN** an entry is a `done` history entry from verification to publishing
- **THEN** its row shows a "Verification" badge, "→", a "Publishing" badge and the note "queued", and no "Moved here"

#### Scenario: Closed
- **WHEN** an entry is a `merged` history entry from merging to closed
- **THEN** its row shows a "Merging" badge, "→", a "Closed" badge and the note "merged"

#### Scenario: Cancelled by you
- **WHEN** an entry is a `cancelled` history entry from planning to cancelled
- **THEN** its row shows a "Planning" badge, "→", a "Cancelled" badge and the note "by you"

#### Scenario: Plan waits for you
- **WHEN** an entry is a `done` history entry from planning to ready to build
- **THEN** its row shows a "Planning" badge, "→", a "Ready to build" badge and the note "waits for you"

#### Scenario: Move without a note
- **WHEN** an entry is a `revise` history entry from review to revise
- **THEN** its row shows a "Review" badge, "→" and a "Revise" badge, and no note

#### Scenario: Checks passed
- **WHEN** an entry is a gate in verification that passed
- **THEN** its row shows a "Verification" badge and "checks passed" in the default text colour

#### Scenario: Gate failed
- **WHEN** an entry is a gate in building that failed
- **THEN** its row shows a "Building" badge and "checks failed" in the failure red

#### Scenario: Agent done
- **WHEN** an entry is a `reported done` history entry in building
- **THEN** its row shows a "Building" badge and "agent done"

#### Scenario: Agent crashed
- **WHEN** an entry is an `agent stalled` history entry in building with details `exit` `failed`
- **THEN** its row shows a "Building" badge and "agent crashed" in the failure red, and no part of its note

#### Scenario: Agent timed out
- **WHEN** an entry is an `agent stalled` history entry in verification with details `exit` `timed-out`
- **THEN** its row shows a "Verification" badge and "agent timed out"

#### Scenario: Stalled before details
- **WHEN** an entry is an `agent stalled` history entry in building with no details
- **THEN** its row shows a "Building" badge and "agent stalled"

#### Scenario: Questions waiting
- **WHEN** an entry is a `needs-human` history entry in planning with details `on` `questions`
- **THEN** its row shows a "Planning" badge and "questions for you" in amber

#### Scenario: Findings waiting
- **WHEN** an entry is a `needs-human` history entry in verification with no details, noted "7 finding(s) need a decision: factory finding list board-redesign"
- **THEN** its row shows a "Verification" badge and "findings for you" in amber

#### Scenario: Stopped for you
- **WHEN** an entry is a `needs-human` history entry in publishing with details `on` `other`
- **THEN** its row shows a "Publishing" badge and "stopped for you" in amber

#### Scenario: Route
- **WHEN** an entry is a `route human` history entry in review noted "finding F7 needed a decision"
- **THEN** its row shows a "Review" badge and "needs a person", and no "F7"

#### Scenario: Plain event
- **WHEN** an entry is an agent session in building
- **THEN** its row shows a "Building" badge and "agent started" in the default text colour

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
