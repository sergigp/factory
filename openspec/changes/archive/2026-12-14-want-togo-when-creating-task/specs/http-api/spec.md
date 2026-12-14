## ADDED Requirements

### Requirement: Auto build in the add body
`POST /projects/{p}/tasks` SHALL take an optional boolean `auto_build` beside `description` and `slug`, false when absent or null, and create the task with that choice (see `task-lifecycle`, "Auto build flag"). A non-boolean `auto_build` SHALL be refused as any malformed body is.

#### Scenario: Add with auto build
- **WHEN** a client posts `{"description": "Add due dates", "auto_build": true}` to `/api/v1/projects/todo-cli/tasks`
- **THEN** the answer is 200 with the task, whose `auto_build` is true

#### Scenario: Add without the field
- **WHEN** a client posts `{"description": "Add due dates"}`
- **THEN** the answer is 200 with the task, whose `auto_build` is false

#### Scenario: Not a boolean
- **WHEN** a client posts `{"description": "Add due dates", "auto_build": "yes"}`
- **THEN** the answer is 400 `invalid-input` with a message starting "invalid body: ", and no task is created
