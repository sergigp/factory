## MODIFIED Requirements

### Requirement: Task event stream
`GET /api/v1/projects/{p}/tasks/{t}/events` SHALL stream, in the same format, only the events of the project and task the route selects (selection as in `http-api`). Before it streams anything, the request SHALL be refused as `GET /api/v1/projects/{p}/tasks/{t}` refuses it when the project or the task cannot be found, whether the project is named or picked by directory. No event published after the client connected SHALL be missed because of that check.

#### Scenario: Only the followed task
- **WHEN** a client follows `add-due-dates` and tasks `json-output` then `add-due-dates` are cancelled
- **THEN** the client receives exactly one `changed` event, for `add-due-dates`

#### Scenario: Unknown project
- **WHEN** a client follows `GET /api/v1/projects/nope/tasks/add-due-dates/events` and no project `nope` is set up
- **THEN** the answer is 404 `project-not-found` "project 'nope' not found; `factory projects` lists the projects the factory is set up for", not a stream

#### Scenario: Unknown task
- **WHEN** a client follows `ghost` of a project that has no such task, the project named in the route or picked with `directory`
- **THEN** the answer is 404 with `{"error": "task 'ghost' not found", "code": "not-found"}`, not a stream
