## ADDED Requirements

### Requirement: Auto build flag
`factory add` SHALL take an auto build choice, off unless asked for, and store it on the task for its whole life; nothing else changes it. Every task view SHALL carry `auto_build` (boolean). A stored task without the field SHALL be read with `auto_build` false and keep it false when saved again.

#### Scenario: Add with auto build
- **WHEN** a human runs `factory add "Add due dates" --auto-build`
- **THEN** the task `add-due-dates` is created in `backlog` as any other, and its view has `auto_build` true

#### Scenario: Add without auto build
- **WHEN** a human runs `factory add "Add due dates"`
- **THEN** the task's view has `auto_build` false

#### Scenario: Task stored before the flag
- **WHEN** a task file written before this change, with no `auto_build`, is read
- **THEN** its view has `auto_build` false

### Requirement: Auto build past ready-to-build
When `advance` moves a task with `auto_build` true from `planning` to `ready-to-build` (a `done` report and a passed gate), the task SHALL instead move from `planning` straight to `building` in one history entry with event `auto build`, never stopping in `ready-to-build`. Its note SHALL be what `factory build` would leave: the revised-plan note when the task was in `building` before, else none. It then waits on `agent`.

#### Scenario: First plan of an auto-build task
- **WHEN** the planning agent of an auto-build task reports `done` and the gate passes
- **THEN** the task is in `building` with no note, waits on `agent`, and its last history entry is `auto build` from `planning` to `building`

#### Scenario: Plan revised after a plan gap
- **WHEN** an auto-build task was sent back from `building` by a plan gap with reason "say what overdue means", a human answered, and planning reports `done` with a passed gate
- **THEN** the task is in `building` with note `plan revised after: say what overdue means`, and its last history entry is `auto build` with that note

#### Scenario: Failed gate
- **WHEN** the planning agent of an auto-build task reports `done` and the gate fails
- **THEN** the task stays in `planning` with the failed gate counted, as any other task

#### Scenario: Questions still stop the task
- **WHEN** the planning agent of an auto-build task reports `needs-human`
- **THEN** the task is blocked in `planning`, waiting on `human`

#### Scenario: Without the flag
- **WHEN** the planning agent of a task with `auto_build` false reports `done` and the gate passes
- **THEN** the task moves to `ready-to-build` with event `done` and waits on `human`

#### Scenario: Scheduler goes on with building
- **WHEN** the scheduler runs an auto-build task's planning and the plan passes its gate
- **THEN** the same run starts the building agent without any human move

## MODIFIED Requirements

### Requirement: History
The system SHALL append one history entry for every move and every in-phase event, with `at` (RFC 3339), `event`, `from`, `to` (equal when the task stayed) and `note` (nullable). Events SHALL be `created`, `edited`, `started`, `approved`, `auto build`, `feedback`, `reported <outcome>`, `needs-human`, `gate failed`, `done`, `plan-gap`, `answered`, `decided`, `agent started`, `agent stalled`, `worktree missing`, `closed`, `cancelled`, and those of `pull-request-review`: `revise`, `rebased`, `round cap reached`, `route auto`, `route human`, `comment <id> <outcome>`, `ready to merge`, `merge postponed`, `merge failed`, `merged`, `merged outside` and `pull request closed`.

#### Scenario: History of a task
- **WHEN** a task was created, planned and then had a gate fail on `test`
- **THEN** `factory history` lists `created`, `started` and `gate failed` with note `test`, oldest first

#### Scenario: Edited task
- **WHEN** a task was created, edited and then planned
- **THEN** `factory history` lists `created`, `edited` and `started`, oldest first

#### Scenario: A review loop
- **WHEN** a published task got route `auto`, went to revise for a comment, the agent recorded `done` for it and reported done, and the factory merged it
- **THEN** `factory history` lists, after `done` into review, `route auto`, `revise: comments`, `agent started`, `comment r12 done: <note>`, `reported done`, `done` back into review, `ready to merge: route auto` and `merged: squash`

#### Scenario: An auto-build task
- **WHEN** an auto-build task was created, planned, and its planning agent reported done with a passed gate
- **THEN** `factory history` lists `created`, `started`, `agent started`, `reported done` and `auto build` into building, and no `done` into ready-to-build

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory history` fails with code `not-found`
