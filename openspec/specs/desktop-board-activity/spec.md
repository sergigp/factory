# desktop-board-activity Specification

## Purpose
The board's Activity column: what happened in the project on screen, newest first, filtered by kind and read page by page, next to the sections.

## Requirements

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
A row SHALL say what happened as a short, natural sentence, never a note, a message, a count or a duration: the task screen has them. A phase named in a row SHALL be shown as its phase badge, where it falls in the sentence; a row SHALL name a phase only where the sentence needs it, and SHALL start with a phase only when it is a phase move.

A history entry whose `from` differs from its `to` SHALL be a phase move: the two phases as phase badges, "<From> → <To>", followed by a short grey note when its event says one: "merged" for `merged` and `merged outside`; "merge failed" for `merge failed`; "by you" for `approved`, `started`, `feedback`, `closed` and `cancelled`; "auto build" for `auto build`; "waits for you" for a `done` move to ready to build; "queued" for a `done` move to building, verification or publishing; no note otherwise.

Every other entry SHALL read, `[Phase]` being its phase (a history entry's `from`) as a badge:
- an agent session: "Agent started [Phase]"; a gate: "Checks passed on [Phase]" or "Checks failed on [Phase]"; a failed run: "Couldn't run [Phase]";
- `reported done`: "Agent finished [Phase]"; `reported plan-gap`: "Found a gap in the plan"; `round cap reached`: "Too many rounds in [Phase]"; `gate failed`: "Checks failed on [Phase]";
- `agent stalled`, by its details' `exit`: "Agent crashed on [Phase]" (`failed`), "Agent was killed on [Phase]" (`killed`), "Agent timed out on [Phase]" (`timed-out`), else "Agent gave up on [Phase]";
- `needs-human`, by its details' `on`: "Questions for you in [Phase]" (`questions`), "Findings to decide in [Phase]" (`findings`), "Stopped in [Phase], needs you" (`other`); an entry without details reads as `questions` when its note starts "<n> question(s)", as `findings` when it starts "<n> finding(s) need a decision", else as `other`;
- `answered`: "You answered"; `decided`: "You decided"; `created`: "Added to the backlog"; `edited`: "You edited the request"; `route auto`: "Will merge on its own"; `route human`: "Needs a person to merge"; `rebased`: "Branch rebased"; `worktree missing`: "Worktree missing"; `pull request closed`: "Pull request closed"; `comment <id> <outcome>`: "Comment <outcome>"; `closed`: "Closed"; `cancelled`: "Cancelled";
- any other event: the event's name, capitalised.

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

#### Scenario: Auto build
- **WHEN** an entry is an `auto build` history entry from planning to building
- **THEN** its row shows a "Planning" badge, "→", a "Building" badge and the note "auto build"

#### Scenario: Move without a note
- **WHEN** an entry is a `revise` history entry from review to revise
- **THEN** its row shows a "Review" badge, "→" and a "Revise" badge, and no note

#### Scenario: Checks passed
- **WHEN** an entry is a gate in verification that passed
- **THEN** its row reads "Checks passed on" then a "Verification" badge, in the default text colour

#### Scenario: Gate failed
- **WHEN** an entry is a gate in building that failed
- **THEN** its row reads "Checks failed on" then a "Building" badge, in the failure red

#### Scenario: Agent finished
- **WHEN** an entry is a `reported done` history entry in building
- **THEN** its row reads "Agent finished" then a "Building" badge

#### Scenario: Agent crashed
- **WHEN** an entry is an `agent stalled` history entry in building with details `exit` `failed`
- **THEN** its row reads "Agent crashed on" then a "Building" badge, in the failure red, and no part of its note

#### Scenario: Agent timed out
- **WHEN** an entry is an `agent stalled` history entry in verification with details `exit` `timed-out`
- **THEN** its row reads "Agent timed out on" then a "Verification" badge

#### Scenario: Stalled before details
- **WHEN** an entry is an `agent stalled` history entry in building with no details
- **THEN** its row reads "Agent gave up on" then a "Building" badge

#### Scenario: Questions waiting
- **WHEN** an entry is a `needs-human` history entry in planning with details `on` `questions`
- **THEN** its row reads "Questions for you in" then a "Planning" badge, in amber

#### Scenario: Findings waiting
- **WHEN** an entry is a `needs-human` history entry in verification with no details, noted "7 finding(s) need a decision: factory finding list board-redesign"
- **THEN** its row reads "Findings to decide in" then a "Verification" badge, in amber

#### Scenario: Stopped for you
- **WHEN** an entry is a `needs-human` history entry in publishing with details `on` `other`
- **THEN** its row reads "Stopped in", a "Publishing" badge, then ", needs you", in amber

#### Scenario: Route
- **WHEN** an entry is a `route human` history entry in review noted "finding F7 needed a decision"
- **THEN** its row reads "Needs a person to merge", with no badge and no "F7"

#### Scenario: Plain event
- **WHEN** an entry is an agent session in building
- **THEN** its row reads "Agent started" then a "Building" badge, in the default text colour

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
- **THEN** the Claude usage and Activity regions are below the Done recently section and the sections span the window's width
