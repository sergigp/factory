## ADDED Requirements

### Requirement: Project archive route
`GET /api/v1/projects/{p}/archive` SHALL answer the project's archived list `{tasks, counts, more}` (see `task-lifecycle`). Its `search`, `outcome`, `offset` and `limit` queries SHALL be passed to the list as given; an `offset` or `limit` that is not a whole number SHALL be refused with `invalid-input` and a message starting with "invalid query: ".

#### Scenario: Archive of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?outcome=cancelled&limit=1`
- **THEN** the answer is 200 with `{"tasks": [...], "counts": {...}, "more": ...}`, at most one task, each `{slug, number, title, description, outcome: "cancelled", pull_request_url, closed_at}`

#### Scenario: Offset that is not a number
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?offset=next`
- **THEN** the answer is 400 `invalid-input` with a message starting with "invalid query: "

#### Scenario: Unknown outcome
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?outcome=lost`
- **THEN** the answer is 400 `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled"

### Requirement: Board without archived tasks
`GET /tasks` and `GET /projects/{p}/tasks` SHALL leave archived tasks out (see `task-lifecycle`); `GET /projects/{p}/tasks/{t}` SHALL still answer an archived task.

#### Scenario: Board after a day
- **WHEN** a task of `todo-cli` was cancelled yesterday and a client sends `GET /tasks`
- **THEN** `todo-cli`'s `tasks` do not hold it, and `GET /projects/todo-cli/tasks/<it>` answers it with `archived` true
