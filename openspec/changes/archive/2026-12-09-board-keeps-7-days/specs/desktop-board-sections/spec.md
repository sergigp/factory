## MODIFIED Requirements

### Requirement: Which section a task goes in
A task SHALL go in the first section that takes it: closed or cancelled with its last update at or after the local midnight 6 days before today (today or the 6 days before) → Done recently, earlier → none; agent running → Running; backlog → Not started; `waits_on` "human" → Needs you; `waits_on` "pull-request" → Pull requests; in the scheduler's queue → Queue; any other (no agent, not queued, or the project not ready) → Needs you.

#### Scenario: Revise at work and waiting
- **WHEN** one task in revise has its agent running and another in revise waits in the scheduler's queue
- **THEN** the first is in Running and the second in Queue

#### Scenario: Review waiting for approval
- **WHEN** a task in review waits for `approval` (`waits_on` "human")
- **THEN** it is in Needs you, not in Pull requests

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it and the scheduler's queue does not list it
- **THEN** it is in Needs you

#### Scenario: Closed yesterday
- **WHEN** a task was closed yesterday
- **THEN** it is in Done recently

#### Scenario: Closed 2 days ago
- **WHEN** on Friday a task was closed on Wednesday
- **THEN** it is in Done recently

#### Scenario: Closed 3 days ago
- **WHEN** on Friday a task was closed on Tuesday at 23:59
- **THEN** it is in Done recently

#### Scenario: Closed 6 days ago
- **WHEN** on Friday a task was closed on the Saturday before at 00:05
- **THEN** it is in Done recently

#### Scenario: Closed 7 days ago
- **WHEN** on Friday a task was closed on the Friday before at 23:59
- **THEN** it is in no section

### Requirement: Done recently rows
Done recently SHALL show one row per task closed or cancelled in the board's 7 days, latest first: the phase badge, the title, then on the right the cost (see "Task cost", tooltip "Cost"), how and when it ended (see "Ended text") and the pull request button when it has one. The columns SHALL line up, each as wide as its widest cell. A row SHALL NOT show the agent time nor a "Merged" badge. The Archive SHALL use the same row (see `desktop-archive`).

#### Scenario: Merged and cancelled today
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and cost 18.8, and one was cancelled at 09:12 today with no pull request and cost 1.5
- **THEN** Done recently lists the first with a "Closed" badge, "$18.80", "✓ Merged at 11:30" and the "PR ↗" button, then the second with a "Cancelled" badge, "$1.50" and "✕ Cancelled at 09:12", and no pull request button

#### Scenario: No agent time
- **WHEN** a task done recently cost $4.00 over 25 minutes of agent time
- **THEN** its row shows "$4.00" and no "25 m"

#### Scenario: Images beside the title
- **WHEN** a task on the board has images attached (`attachment_names` in the board's listing)
- **THEN** a 28px thumbnail of each follows its title, in the order attached, and clicking one opens it at full size in a dialog named after the image
