## MODIFIED Requirements

### Requirement: Blocked state
A task SHALL be blockable only inside `planning`, `building`, `verification` or `publishing`, carrying the reason in `blocked`; blocked is not a phase. It SHALL become blocked when its agent reports `needs-human`, when a round cap is exceeded, when it enters `planning` after a plan gap (see `phase-gates`), or when a run finds its worktree gone, with reason `the task's worktree is missing` (see `agent-runs`). Only `factory answer` SHALL unblock it in place (see `questions`). A stored reason under the legacy key `needs_human` SHALL be read as `blocked`.

#### Scenario: Blocked task refuses a report
- **WHEN** an agent reports `done` on a task blocked with `which date format?`
- **THEN** the command fails with code `blocked` and message `task is blocked: which date format?`

#### Scenario: Blocked task refuses advance
- **WHEN** `factory advance` is run on a blocked task
- **THEN** the command fails with code `blocked`

#### Scenario: Blocked task can be cancelled
- **WHEN** a human cancels a blocked task
- **THEN** the task is `cancelled` and no longer blocked

### Requirement: History
The system SHALL append one history entry for every move and every in-phase event, with `at` (RFC 3339), `event`, `from`, `to` (equal when the task stayed) and `note` (nullable). Events SHALL be `created`, `started`, `approved`, `feedback`, `reported <outcome>`, `needs-human`, `gate failed`, `done`, `plan-gap`, `answered`, `decided`, `agent started`, `agent stalled`, `worktree missing`, `closed` and `cancelled`.

#### Scenario: History of a task
- **WHEN** a task was created, planned and then had a gate fail on `test`
- **THEN** `factory history` lists `created`, `started` and `gate failed` with note `test`, oldest first

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory history` fails with code `not-found`

