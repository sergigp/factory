## ADDED Requirements

### Requirement: Phase beside the task
The side of the task screen SHALL start, above the human's move, with a "Phase" section showing the task's phase as a label ("Backlog", "Planning", "Ready to build", …, "Closed", "Cancelled"), coloured by the tone of where the task stands (waiting on the human, an agent at work, or neither; see `desktop-board`).

#### Scenario: Plan waiting for approval
- **WHEN** a task in ready-to-build is opened
- **THEN** the side's "Phase" section reads "Ready to build" in the tone of a task waiting on the human

#### Scenario: Cancelled task
- **WHEN** a cancelled task is opened
- **THEN** the side's "Phase" section reads "Cancelled"

### Requirement: Time in the phase
The "Phase" section SHALL show "In this phase: <time>", the time since the task entered its current phase: the latest history entry that moved it into that phase, or the entry that created it for a task in the backlog. The time SHALL read "just now" under a minute, then whole days, hours and minutes as "<d>d <h>h <m>m" with the zero parts left out ("1m", "1h", "1h 5m", "2d 3h"). It SHALL stay current while the screen is open. With no such history entry, only the label SHALL be shown.

#### Scenario: Entered a while ago
- **WHEN** a task that moved to ready-to-build 25 minutes ago is opened
- **THEN** the "Phase" section reads "In this phase: 25m"

#### Scenario: Just entered
- **WHEN** a task that moved to planning 30 seconds ago is opened
- **THEN** the "Phase" section reads "In this phase: just now"

#### Scenario: Back in a phase
- **WHEN** a task went planning → ready-to-build 50 minutes ago and was sent back to planning 10 minutes ago
- **THEN** the "Phase" section reads "In this phase: 10m"

#### Scenario: Phase entry unknown
- **WHEN** a task in publishing has no history entry that moved it into publishing
- **THEN** the "Phase" section shows "Publishing" and no "In this phase" line

## REMOVED Requirements

### Requirement: Phase bar
**Reason**: Replaced by the phase label beside the task ("Phase beside the task"): the strip of every phase took room and said little.
**Migration**: The task's phase, cancelled included, is read from the side's "Phase" section.
