## MODIFIED Requirements

### Requirement: Main panel by need
The middle of the screen SHALL show, by the task's need: questions → the questions panel; findings → the findings panel; plan-gap → the plan-gap panel; blocked → the checks panel; plan → the plan viewer; anything else → an overview. Below every panel but the plan viewer, the screen SHALL show the task's change (see "Change under every panel"). The panel SHALL start fresh (its inputs reset) whenever the task's need changes.

#### Scenario: Plan ready
- **WHEN** a task in ready-to-build is opened
- **THEN** the plan viewer is shown in the middle and the verdict beside it

#### Scenario: Findings with the change
- **WHEN** a task in verification waits on findings and has plan files
- **THEN** the findings panel is shown, and the "Change" section with the plan viewer below it

#### Scenario: Plan gap
- **WHEN** a task whose need is plan-gap is opened
- **THEN** the plan-gap panel is shown in the middle, with no Checks section, and the decision for the planner beside it

### Requirement: Checks panel
For a task whose need is blocked (blocked without questions, findings or a plan gap), the middle SHALL be headed "<Phase> stopped: <reason>", add "The last attempt failed: <checks>." when known, and offer a Checks section that never runs by itself. "Run the checks now" SHALL ask the factory for the phase's gate checks, reading "Running the checks in the worktree…" while disabled; a failure SHALL be shown as a danger notice in the section.

#### Scenario: Run the checks
- **WHEN** the user clicks "Run the checks now"
- **THEN** each check is listed as Pass or Fail, the output of each failed check is shown, and the button becomes "Run checks again"

### Requirement: Answering a blocked task
For a task whose need is blocked (blocked without questions, findings or a plan gap), the side SHALL offer "Your answer" with an optional comment and "Answer and resume <phase>", which sends the comment as the answer.

#### Scenario: Resume
- **WHEN** the user answers a task blocked in building and the factory accepts
- **THEN** the board is shown with "Answer sent. An agent resumed building."

## ADDED Requirements

### Requirement: Plan-gap panel
For a task whose need is plan-gap, the middle SHALL be headed "Sent back from <Phase>: the plan must change", <Phase> being the phase its `plan_gap` names. Under "To decide" it SHALL show the agent's reason, or "The agent gave no reason." without one, then say "The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.", then the agent sessions.

#### Scenario: Sent back from building
- **WHEN** a task sent back from building with reason "the plan must say what an overdue todo is" is opened
- **THEN** the middle is headed "Sent back from Building: the plan must change", shows "the plan must say what an overdue todo is" under "To decide", says the code built so far stays, and offers no "Run the checks now"

### Requirement: Deciding a plan gap
For a task whose need is plan-gap, the side SHALL offer "Your decision" with a required field labelled "Your decision for the planner" and "Send decision, plan again", disabled while the field is empty or blank. Sending SHALL answer the task with the decision as its comment; once accepted, the board SHALL be shown with "Decision sent. An agent resumed planning.".

#### Scenario: Decision sent
- **WHEN** the user writes "Overdue means past its due date at midnight" and clicks "Send decision, plan again"
- **THEN** the factory is asked to answer the task with that text as its comment, and the board is shown with "Decision sent. An agent resumed planning."

#### Scenario: No decision written
- **WHEN** the field is empty or holds only spaces
- **THEN** "Send decision, plan again" is disabled and nothing is sent

### Requirement: Phase path
The "Phase" section SHALL show, under the phase label, the list "Phase path" of the phases the task went through, oldest first, from the backlog to its current phase, one step per phase move in its history. A phase the task entered for the n-th time (n > 1) SHALL read "<Phase> · <n-th> pass" ("2nd", "3rd", "4th"…). The current phase SHALL be the last step. A task that never left the backlog SHALL show no path.

#### Scenario: Back in planning after building
- **WHEN** a task went backlog → planning → ready-to-build → building → planning
- **THEN** the path reads "Backlog", "Planning", "Ready to build", "Building", "Planning · 2nd pass", the last as the current step

#### Scenario: Third pass
- **WHEN** a task's plan was sent back twice by feedback
- **THEN** its last step reads "Planning · 3rd pass"

#### Scenario: Still in the backlog
- **WHEN** a task in the backlog is opened
- **THEN** the "Phase" section shows no phase path

### Requirement: History notes shown once
In the history beside the task, a `done` or `plan-gap` entry whose note is the same as the note of the latest `reported <outcome>` entry before it SHALL be said without its note. Any other entry keeps its note.

#### Scenario: Plan gap reason once
- **WHEN** a task's history has "reported plan-gap" with note R followed by "plan-gap" into planning with note R
- **THEN** the history reads "The agent found a gap in the plan: R." and "Back to Planning for a gap in the plan."

#### Scenario: Different notes
- **WHEN** a "done" entry's note differs from the report's before it
- **THEN** both entries keep their notes

### Requirement: Long history notes
In the history beside the task, a note longer than 140 characters SHALL be cut to its first 140 characters followed by "…", with a "more" button that shows the whole sentence and becomes "less", which cuts it again.

#### Scenario: Long feedback
- **WHEN** the history holds feedback of 300 characters
- **THEN** its entry shows the first 140 characters, "…" and "more"; clicking "more" shows the whole feedback and "less"

#### Scenario: Short note
- **WHEN** a note has 140 characters or fewer
- **THEN** it is shown whole, with no "more"

### Requirement: Session log from the history
In the history beside the task, an "An agent started <phase>." entry SHALL offer "Open log" when the task has the session that agent started: the latest session of that phase that started at or before the entry and after the task's previous agent start. "Open log" SHALL open the log dialog on that session (see "Agent sessions and log dialog"). An entry with no such session SHALL offer nothing.

#### Scenario: Open the log of an agent start
- **WHEN** an agent started building at 10:00:03 and the task has the session `20260101T100003Z-building.jsonl`
- **THEN** the entry "An agent started building." offers "Open log", which opens the log dialog with that log's name as subtitle

#### Scenario: No session for an agent start
- **WHEN** an agent start has no session in its phase since the previous agent start
- **THEN** its entry offers no "Open log"
