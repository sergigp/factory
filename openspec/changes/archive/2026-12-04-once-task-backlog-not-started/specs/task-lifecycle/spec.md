## ADDED Requirements

### Requirement: Edit a backlog task
`factory edit <task> <description>` SHALL replace the description of a task in `backlog` with the one given, trimmed, and reply with the task view. A description that differs from the current one SHALL clear the task's `title`, append a history entry `edited` (from and to `backlog`, note null) and update `updated_at`. A description equal to the current one after trimming SHALL leave the task unchanged. The slug SHALL NOT change. A task in any other phase SHALL be refused.

#### Scenario: Edit a backlog task
- **WHEN** a human runs `factory edit add-due-dates "Add due dates and an overdue filter"` on a backlog task titled "Due dates for todos"
- **THEN** the reply is the task with description `Add due dates and an overdue filter`, `"title": null` and phase `backlog`
- **AND** its history ends with `edited` and its `updated_at` is the time of the edit

#### Scenario: Same description
- **WHEN** the description given equals the task's current one once trimmed
- **THEN** the reply is the task as it was: same title, history and `updated_at`

#### Scenario: Edit a task that started planning
- **WHEN** the task is in `planning`
- **THEN** the command fails with code `illegal-move` and message `cannot edit a task in planning`, and the task is unchanged

#### Scenario: Blank description
- **WHEN** the description given is blank
- **THEN** the command fails with code `invalid-input` and message `task description must not be empty`

#### Scenario: Edit a missing task
- **WHEN** no task has that slug
- **THEN** the command fails with code `not-found`

## MODIFIED Requirements

### Requirement: History
The system SHALL append one history entry for every move and every in-phase event, with `at` (RFC 3339), `event`, `from`, `to` (equal when the task stayed) and `note` (nullable). Events SHALL be `created`, `edited`, `started`, `approved`, `feedback`, `reported <outcome>`, `needs-human`, `gate failed`, `done`, `plan-gap`, `answered`, `decided`, `agent started`, `agent stalled`, `worktree missing`, `closed` and `cancelled`.

#### Scenario: History of a task
- **WHEN** a task was created, planned and then had a gate fail on `test`
- **THEN** `factory history` lists `created`, `started` and `gate failed` with note `test`, oldest first

#### Scenario: Edited task
- **WHEN** a task was created, edited and then planned
- **THEN** `factory history` lists `created`, `edited` and `started`, oldest first

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory history` fails with code `not-found`
