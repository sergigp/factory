## ADDED Requirements

### Requirement: History details
A history entry SHALL carry an optional `details` object next to `note`, with a `kind`, only for `agent stalled` and `needs-human` entries (see "Details of a stalled agent" and "Details of a stop for a human"). Every other entry SHALL have no `details`. An entry stored without `details` SHALL read as having none, and `details` SHALL be left out of a stored entry that has none.

#### Scenario: Stored before details
- **WHEN** a task file's history entries have no `details` field
- **THEN** the task reads as before and its entries have no `details`

#### Scenario: Other events
- **WHEN** a task is started
- **THEN** its `started` entry has no `details`

### Requirement: Details of a stalled agent
An `agent stalled` entry SHALL have `details` `{"kind": "agent-stalled", "exit": <how the session ended>}`: `failed` when the agent exited with a non-zero status, `killed` when a signal killed it, `timed-out` when it ran out of time and was stopped, `ended` otherwise.

#### Scenario: Agent crashed
- **WHEN** a building agent exits with status 1 without reporting an outcome
- **THEN** the task's `agent stalled` entry has `details` `{"kind": "agent-stalled", "exit": "failed"}` and its note is unchanged

#### Scenario: Agent timed out
- **WHEN** a verification agent runs out of time and is stopped without reporting an outcome
- **THEN** the `agent stalled` entry has `details` `{"kind": "agent-stalled", "exit": "timed-out"}`

### Requirement: Details of a stop for a human
A `needs-human` entry SHALL have `details` `{"kind": "waiting", "on": <what the task waits for>}`: `questions` when the task has an open question when the agent reports needs-human, else `findings` when one of its findings awaits a decision, else `other`.

#### Scenario: Waiting on questions
- **WHEN** a planning agent asks two questions and reports `needs-human` with "2 question(s): factory question list add-due-dates --open"
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "questions"}`

#### Scenario: Waiting on findings
- **WHEN** a verification agent records a finding that needs a decision, has no open question, and reports `needs-human`
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "findings"}`

#### Scenario: Waiting on something else
- **WHEN** a publishing agent with no open question and no finding awaiting a decision reports `needs-human` with "CI check 'lint' is red"
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "other"}`
