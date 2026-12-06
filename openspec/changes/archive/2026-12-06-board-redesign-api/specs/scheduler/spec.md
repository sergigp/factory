## ADDED Requirements

### Requirement: Current log in task views
Every task view the server answers with (a task, a project's tasks, `GET /tasks`) SHALL carry `current_log`: the name of the log of the session the server's scheduler has at work on the task, as `running[].log` in the scheduler status names it; null when none is at work, also between two sessions of a run.

#### Scenario: Session at work
- **WHEN** the scheduler's agent works on `add-due-dates` and writes `20260101T000000Z-building.jsonl`
- **THEN** `GET …/tasks/add-due-dates` answers `"current_log": "20260101T000000Z-building.jsonl"`

#### Scenario: No session at work
- **WHEN** no agent works on `add-due-dates`
- **THEN** its view has `"current_log": null`
