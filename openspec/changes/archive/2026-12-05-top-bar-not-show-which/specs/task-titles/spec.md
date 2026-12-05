## MODIFIED Requirements

### Requirement: Title made after a task is added
When the server adds a task, it SHALL answer at once with the task, its `title` null and its `title_pending` true, and then, in the background, ask the title agent for a title. When the agent answers with a usable title, the server SHALL store it on the task and publish `changed` for the task. Making a title SHALL change neither the task's `updated_at` nor its history.

#### Scenario: Title arrives after the add
- **WHEN** a client sends `POST /projects/{p}/tasks` with a long description and the title agent answers "Due dates and overdue filter for todos"
- **THEN** the answer is 200 with the task, `"title": null` and `"title_pending": true`
- **AND** soon after, `GET /projects/{p}/tasks/{t}` shows `"title": "Due dates and overdue filter for todos"`, `"title_pending": false`, the same `updated_at` as the add answered with, and only the `created` history entry
- **AND** a `changed` event names the task

### Requirement: Failed title leaves the task as it was
A title agent that cannot be started, exits with an error, is stopped or answers nothing usable SHALL leave the task untouched: no title, the add unaffected. The server SHALL then publish `changed` for the task, so clients see its `title_pending` turn false. The server SHALL say the failure on its error stream, naming the project and the task. It SHALL NOT ask again for that task until the server starts again.

#### Scenario: Agent not logged in
- **WHEN** the title agent exits with an error after a task is added
- **THEN** the add answered 200 as usual, the task keeps `"title": null` with `"title_pending": false`, a second `changed` event names the task, and the server's error stream says no title could be made for the task

### Requirement: Title in task views and records
Every task view in JSON (HTTP answers, `--json` output) SHALL carry `title`, a string or null, and `title_pending`, true only while the server's title agent is making the task's title (after an add, an edit or on server start) and false otherwise, also in views made without a server. The task's record (`tasks/<slug>/task.json`) SHALL store `title` only when the task has one, and never `title_pending`; a record without `title` SHALL be read as a task without a title.

#### Scenario: Record from before titles
- **WHEN** a task's record has no `title` field
- **THEN** the task is read as it was, with `"title": null` in its view

#### Scenario: Untitled task is stored as before
- **WHEN** a task without a title is saved
- **THEN** its record has no `title` field and no `title_pending` field

#### Scenario: Title being made
- **WHEN** a task was added and the title agent has not answered yet
- **THEN** `GET /projects/{p}/tasks/{t}`, `GET /projects/{p}/tasks` and `GET /tasks` show the task with `"title": null` and `"title_pending": true`

#### Scenario: Without a server
- **WHEN** `factory status <task> --json` runs with no server
- **THEN** the view has `"title_pending": false`

### Requirement: Title made again after an edit
When the server edits a task's description, it SHALL answer at once with the task, its `title` null and its `title_pending` true, and then, in the background, ask the title agent for a title of the new description, as after an add. A task that still has its title after the edit (its description did not change) SHALL keep it without asking the agent.

#### Scenario: New title after an edit
- **WHEN** a client sends `POST /projects/{p}/tasks/{t}/edit` with a new description and the title agent answers "Due dates and overdue filter"
- **THEN** the answer is 200 with the new description, `"title": null` and `"title_pending": true`
- **AND** soon after, the task shows `"title": "Due dates and overdue filter"` with the `updated_at` the edit answered with, and a `changed` event names the task
