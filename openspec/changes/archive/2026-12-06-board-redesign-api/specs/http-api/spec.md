## ADDED Requirements

### Requirement: Project activity route
`GET /api/v1/projects/{p}/activity` SHALL answer `{entries}`, the project's activity (see `task-timeline`), each entry `{task, title, entry}`, `entry` a timeline entry as `GET …/timeline` has it. Its `limit` and `before` queries SHALL be passed to the activity as given; a `limit` that is not a whole number SHALL be refused with `invalid-input` and a message starting with "invalid query: ".

#### Scenario: Activity of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/activity?limit=2`
- **THEN** the answer is 200 with `{"entries": [...]}`, at most two entries, newest first, each `{task, title, entry: {kind, at, phase, …}}`

#### Scenario: Limit that is not a number
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/activity?limit=many`
- **THEN** the answer is 400 `invalid-input` with a message starting with "invalid query: "
