# task-numbers Specification

## Purpose
TBD - created by archiving change board-feedback-followup. Update Purpose after archive.

## Requirements

### Requirement: Task number
Every task SHALL have a `number`, a positive integer unique within its project, kept in its record (`tasks/<slug>/task.json`, field `number`) and never changed. A task added with `factory add` (or `POST` of a new task) SHALL get one more than the highest number of the project's tasks, 1 in a project with none. Numbers SHALL be allocated while task creation holds its lock, so two tasks added at once never share a number. A removed task's number MAY be given again only when it was the highest.

#### Scenario: First task
- **WHEN** a task is added to a project with no tasks
- **THEN** its view has `"number": 1`

#### Scenario: Next task
- **WHEN** a project's tasks are numbered 1 to 4 and a task is added
- **THEN** its view has `"number": 5`

#### Scenario: Gaps are not filled
- **WHEN** a project has tasks numbered 1 and 3 and a task is added
- **THEN** its view has `"number": 4`

### Requirement: Numbering existing tasks
Task records stored without a `number` SHALL be read as tasks without one, and SHALL be numbered by creation date (oldest first, ties by slug), after the highest number already stored in the project: when the server starts, for every project it knows, and before a task is added. Each such task SHALL be numbered while holding its own lock, re-read under it, and left alone if it got a number meanwhile.

#### Scenario: Upgrade
- **WHEN** a project has three tasks stored without `number`, created on 1, 2 and 3 Dec, and the server starts
- **THEN** their views have `number` 1, 2 and 3 in that order

#### Scenario: Added before the server ran
- **WHEN** a project has two tasks stored without `number` and `factory add` adds a third
- **THEN** the two get 1 and 2 by creation date and the new task gets 3

#### Scenario: Not yet numbered
- **WHEN** a task stored without `number` is read before it is numbered
- **THEN** its view has `"number": null`

### Requirement: Number in task views and activity
The task view SHALL carry `number` (null while the task has none), and so SHALL every task on a project's board (`GET /tasks`). Each entry of a project's activity (`GET /projects/{project}/activity`) SHALL carry its task's `number` beside `task` and `title`.

#### Scenario: Activity entry
- **WHEN** task `board-redesign`, number 53, moved to ready to build
- **THEN** its activity entry has `"task": "board-redesign"` and `"number": 53`
