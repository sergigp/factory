## MODIFIED Requirements

### Requirement: Error shape and status mapping
Every API answer that is not a success SHALL have the body `{"error": "<message>", "code": "<code>"}`, with a status that follows the code: `invalid-input` 400, `internal` 500, `server-stopping` 503, `origin-not-allowed` and `host-not-allowed` 403, `not-found` and every code ending in `-not-found` 404, every other code 409. A refused command SHALL change nothing.

#### Scenario: Status per code
- **WHEN** the API refuses with `project-not-found`, `question-not-found`, `finding-not-found`, `playbook-not-found` or `log-not-found`
- **THEN** the status is 404
- **AND** `illegal-move`, `blocked`, `not-blocked`, `already-running`, `no-agent-works`, `not-ready-to-run`, `not-initialised`, `decisions-pending`, `pull-request-not-merged`, `work-would-be-lost`, `already-exists`, `not-in-repository` and every other code are 409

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
