## MODIFIED Requirements

### Requirement: Activity column
Next to the sections, under the Claude usage widget, the board SHALL show a region "Activity" headed "Activity" with the muted "today", listing the project's activity newest first, one compact row per entry on one line: its time of day, the task's "#<number>" (left out while it has none), the entry's phase as a phase badge (see `desktop-board-sections`, "Phase badge") and what happened (see "What an activity row says"), cut with "…" to the line. A row SHALL NOT show the task's title; the title (its slug when it has none) SHALL be the row's tooltip. Each row SHALL be one button that opens the task screen of its task; its accessible name is its visible text. The full notes live on the task screen, not in the row.

#### Scenario: Rows
- **WHEN** at 12:20 the factory moved "Traceability" (#12) from ready to build to building and at 12:41 a run of "Attachments" (#14) failed with "exit 1" in building
- **THEN** the column lists "12:41 #14" with a "Building" badge and "Run failed: exit 1", then "12:20 #12" with a "Building" badge and "Ready to build → Building", and neither row shows "Attachments" or "Traceability"

#### Scenario: Title as tooltip
- **WHEN** the user hovers the row of task #14 "Attachments"
- **THEN** its tooltip reads "Attachments"

#### Scenario: Open the task
- **WHEN** the user clicks an activity row of task `attachments`
- **THEN** the task screen of `attachments` opens

#### Scenario: Long note
- **WHEN** an entry is a plan gap reported in verification whose note is 900 characters long
- **THEN** its row is one line reading "Found a gap in the plan" after its badge, and no part of the note is shown

### Requirement: What an activity row says
A row's badge SHALL be the entry's phase: the phase moved to for a history entry, the session's, gate's or run's phase otherwise. What happened SHALL be, with no history note shown:
- `needs-human`: "<n> questions for you" ("1 question for you") when its note starts "<n> question(s)", "<n> findings need your decision" ("1 finding needs your decision") when it starts "<n> finding(s) need a decision", else "Stopped for you";
- `reported plan-gap`: "Found a gap in the plan"; `plan-gap`: "Back for a gap in the plan"; `round cap reached`: "Too many rounds: stopped for you"; `gate failed`: "Checks failed";
- another history entry whose `from` differs from its `to`: the move "<From> → <To>", each phase named as its badge names it and in its phase's text colour;
- a history entry to closed or cancelled that does not change phase: "Closed" or "Cancelled";
- another history entry: its sentence as the task's Activity tab says it with no note, without its final ".";
- an agent session: "Agent started"; a gate: "Checks passed" or "Checks failed"; a failed run: "Run failed: <message>".

#### Scenario: Phase move
- **WHEN** an entry is a `done` history entry from verification to publishing
- **THEN** its row shows a "Publishing" badge and "Verification → Publishing", "Verification" in the verification text colour and "Publishing" in the publishing text colour, and no "Moved here"

#### Scenario: Closed
- **WHEN** an entry is a history entry from merging to closed
- **THEN** its row shows a "Closed" badge and "Merging → Closed"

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
