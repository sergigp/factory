## MODIFIED Requirements

### Requirement: Project and scheduler routes
The API SHALL have these routes, each answering the JSON of the view named in its scenario: `GET /projects`, `POST /projects`, `GET /tasks`, `GET /projects/{p}/config`, `GET /projects/{p}/tasks`, `POST /projects/{p}/tasks`, `GET /scheduler`, `POST /scheduler/pause`, `POST /scheduler/resume`, `POST /scheduler/queue/move`, `GET /events` (paths relative to `/api/v1`).

#### Scenario: Projects
- **WHEN** a client sends `GET /projects`
- **THEN** the answer is an array of `{name, repository, readiness}`, `readiness` being `{ready, missing}` (see `project-readiness`)

#### Scenario: Init
- **WHEN** a client sends `POST /projects` with `{"repository": "<absolute path>"}`
- **THEN** the repository is set up and the answer is the `init` view (`created`, `base_branch`, `config_file`, `readiness`, …)

#### Scenario: Board of every project
- **WHEN** a client sends `GET /tasks`, optionally with `waiting=true`
- **THEN** the answer is an array of `{name, repository, readiness, tasks, error}`, one per project, `error` set when that project's tasks could not be read, and each task carrying its `problem`
- **AND** with a `project` query the answer is 400 `invalid-input` "--all lists every project; it cannot be combined with --project"

#### Scenario: Project routes
- **WHEN** a client sends `GET /projects/{p}/config`, `GET /projects/{p}/tasks` (optionally `waiting=true`), or `POST /projects/{p}/tasks` with `{description, slug?}`
- **THEN** the answer is the config view, an array of tasks, or the new task, respectively

#### Scenario: Scheduler routes
- **WHEN** a client sends `GET /scheduler`, or `POST /scheduler/pause` or `POST /scheduler/resume` with optional `{project}`
- **THEN** the answer is the scheduler status (see `scheduler`)

#### Scenario: Move in the queue
- **WHEN** a client sends `POST /scheduler/queue/move` with `{project, task, position}`, `position` a non-negative integer
- **THEN** the answer is the scheduler status after the move (see `scheduler`)
- **AND** a task that is not queued answers 404 `not-found`, and a body without one of the fields, or with a negative `position`, answers 400 `invalid-input`
