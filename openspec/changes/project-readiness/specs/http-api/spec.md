# Spec Delta

## MODIFIED Requirements

### Requirement: Project and scheduler routes
The API SHALL have these routes, each answering the JSON of the view named in its scenario: `GET /projects`, `POST /projects`, `GET /tasks`, `GET /projects/{p}/config`, `GET /projects/{p}/tasks`, `POST /projects/{p}/tasks`, `GET /scheduler`, `POST /scheduler/pause`, `POST /scheduler/resume`, `GET /events` (paths relative to `/api/v1`).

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

### Requirement: Error shape and status mapping
Every API answer that is not a success SHALL have the body `{"error": "<message>", "code": "<code>"}`, with a status that follows the code: `invalid-input` 400, `internal` 500, `server-stopping` 503, `origin-not-allowed` and `host-not-allowed` 403, `not-found` and every code ending in `-not-found` 404, every other code 409. A refused command SHALL change nothing.

#### Scenario: Status per code
- **WHEN** the API refuses with `project-not-found`, `question-not-found`, `finding-not-found`, `playbook-not-found` or `log-not-found`
- **THEN** the status is 404
- **AND** `illegal-move`, `blocked`, `not-blocked`, `already-running`, `no-agent-works`, `project-not-ready`, `not-initialised`, `decisions-pending`, `pull-request-not-merged`, `work-would-be-lost`, `already-exists`, `not-in-repository` and every other code are 409

#### Scenario: Illegal move
- **WHEN** a client posts `…/tasks/add-due-dates/build` for a task in the backlog
- **THEN** the answer is 409 with `{"error": "cannot build a task in backlog", "code": "illegal-move"}` and the task is unchanged

#### Scenario: Unknown task
- **WHEN** a client reads `…/tasks/add-due-dates` and there is no such task
- **THEN** the answer is 404 with `{"error": "task 'add-due-dates' not found", "code": "not-found"}`

#### Scenario: Unreadable factory home
- **WHEN** the factory home is a file and a client sends `GET /api/v1/projects`
- **THEN** the answer is 500 `internal` "could not read <home>: Not a directory (os error 20)"

#### Scenario: Run on a stopping server
- **WHEN** a client posts `…/tasks/add-due-dates/run` while the server is stopping
- **THEN** the answer is 503 with `{"error": "the factory server is stopping: it starts no agent", "code": "server-stopping"}`

#### Scenario: Project not ready
- **WHEN** a client posts `…/tasks/add-due-dates/plan` in a project that is not ready
- **THEN** the answer is 409 with code `project-not-ready`, and no worktree is created
