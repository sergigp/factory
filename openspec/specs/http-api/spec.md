# http-api Specification

## Purpose
The factory server's JSON API over HTTP under `/api/v1`: its routes, how a request names its project and task, request bodies and queries, response and error shapes, the error-code to HTTP-status mapping, and the host and origin checks that guard it.
What each verb does is specified by the domain capabilities (`task-lifecycle`, `phase-gates`, `questions`, `findings`, `project-setup`, `agent-runs`, `scheduler`); the streams are `live-events`; the web UI outside `/api` is `server-runtime`.

## Requirements

### Requirement: API root and version
Every API route SHALL live under `/api/v1`. `GET /api/v1/version` SHALL answer `{"version": "<binary version>", "api_version": 1}`. A path whose first non-empty, non-`.` segment is `api` SHALL never be answered by the web UI: one matching no route SHALL be refused with `not-found` "the API has no route <path>" (404).

#### Scenario: Version
- **WHEN** a client sends `GET /api/v1/version` to a 0.1.0 build
- **THEN** the answer is 200 with `{"version": "0.1.0", "api_version": 1}`

#### Scenario: Other API version
- **WHEN** a client sends `GET /api/v2/version`
- **THEN** the answer is 404 with `{"error": "the API has no route /api/v2/version", "code": "not-found"}`

#### Scenario: Extra slashes
- **WHEN** a client sends `GET //api/v1/version`
- **THEN** the answer is 404 with `{"error": "the API has no route //api/v1/version", "code": "not-found"}`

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

### Requirement: Task query routes
The API SHALL have these read routes on a task, relative to `/api/v1/projects/{p}/tasks/{t}`: the task itself, `/history`, `/gate`, `/instructions`, `/plan`, `/logs`, `/timeline`, `/questions`, `/findings`, `/comments` and `/events`, all `GET`.

#### Scenario: Task views
- **WHEN** a client reads the task, `/history`, `/gate`, `/instructions` or `/plan`
- **THEN** the answer is the task view, an array of `{at, event, from, to, note}`, `{slug, phase, passed, checks: [{name, passed, detail}]}`, `{instructions}`, or `{slug, files: [{path, content}]}`

#### Scenario: Logs
- **WHEN** a client sends `GET …/logs`, or `GET …/logs?name=<name>`
- **THEN** the answer is `{slug, logs: [{name, bytes}]}`, or `{name, content}` of that log
- **AND** with `follow=true` the answer is a log stream (see `live-events`)

#### Scenario: Questions and findings
- **WHEN** a client sends `GET …/questions` (optionally `open=true`) or `GET …/findings`
- **THEN** the answer is `{slug, open, questions}` or `{slug, open, findings}`

#### Scenario: Comments
- **WHEN** a client sends `GET …/comments`
- **THEN** the answer is `{slug, waiting, comments}`, `waiting` counting the comments that wait for an outcome and `comments` as `factory comments` lists them (see `pull-request-review`)

#### Scenario: Failing gate is not an error
- **WHEN** a client reads `…/gate` and the `lint` check fails
- **THEN** the answer is 200 with `passed: false` and the check `{"name": "lint", "passed": false, "detail": "`cargo clippy` failed"}`

#### Scenario: Timeline
- **WHEN** a client sends `GET …/timeline`
- **THEN** the answer is `{slug, entries}`, the task's timeline oldest first (see `task-timeline`)
- **AND** for a task that does not exist it is 404 `not-found`

### Requirement: Task command routes
The API SHALL have these command routes on a task, relative to `/api/v1/projects/{p}/tasks/{t}`: `DELETE` on the task (`remove`), `POST /plan`, `POST /run`, `POST /questions`, `POST /findings`, `POST /findings/fixed`, `POST /comments/{id}`, and `POST /{verb}` for `build`, `close`, `advance`, `feedback`, `answer`, `cancel`, `report`, `edit`, `route` and `approve`. An `advance` that did not move the task SHALL still be 200.

#### Scenario: Verb bodies
- **WHEN** a client posts a verb
- **THEN** `build`, `close`, `advance`, `plan`, `approve` and `run` need no body (one sent to `run` is ignored), `feedback` takes `{text}`, `answer` `{answers?: [{question, answer}], decisions?: [{finding, decision}], comment?}`, `cancel` `{force?}` (default false), `report` `{outcome, reason?, complexity?, complexity_reason?, deploy_steps?, manual_rollback?}` (the flags default to false), `edit` `{description}`, `route` `{route, reason?}`, `questions` `{question, context?, options, recommendation}`, `findings` `{severity, category, location, summary, status, risk?, recommendation?}`, `findings/fixed` `{ids}`, `comments/{id}` `{outcome, note, reply?, finding?, question?}`

#### Scenario: Verb answers
- **WHEN** a command succeeds
- **THEN** `DELETE` answers `{slug, phase}`, `advance` answers `{slug, from, to, moved, blocked, waits_on, checks, next_steps}`, `questions` the question, `findings` the finding, `comments/{id}` the comment, and the others the task

#### Scenario: Advance that does not move
- **WHEN** a client posts `…/advance` and the gate fails
- **THEN** the answer is 200 with `moved: false` and `from` equal to `to`

#### Scenario: Edit a backlog task
- **WHEN** a client posts `…/edit` with `{"description": "Add due dates and an overdue filter"}` on a backlog task
- **THEN** the answer is 200 with the task, its new description and `"title": null`, and a `changed` event names the task

#### Scenario: Route refused
- **WHEN** a client posts `…/route` with `{"route": "auto"}` and a hard rule applies
- **THEN** the answer is 409 with code `human-route-required`

### Requirement: Project and task selection
A route's `{p}` SHALL name the project unless it is `-`; then the `project` query SHALL name it or, without one, the project SHALL be the one whose repository contains the `directory` query, which SHALL be an absolute path on the server's machine. A `{t}` of `-` SHALL be replaced by the `task` query when given. Names given this way SHALL be passed on as typed and refused as the core refuses them.

#### Scenario: Project of a directory
- **WHEN** a client sends `GET /api/v1/projects/-/tasks?directory=<absolute repo path>`
- **THEN** the answer lists that repository's project's tasks

#### Scenario: Project by name
- **WHEN** a client sends `GET /api/v1/projects/repository/tasks` with no query
- **THEN** the answer lists project `repository`'s tasks

#### Scenario: Neither project nor directory
- **WHEN** a client sends `GET /api/v1/projects/-/tasks` with no query
- **THEN** the answer is 400 `invalid-input` "name a project, or say where you work: /projects/-/… needs the `project` or the `directory` query parameter"

#### Scenario: Relative directory
- **WHEN** the `directory` query is `code/todo-cli`
- **THEN** the answer is 400 `invalid-input` "`directory` must be an absolute path on the server's machine, not 'code/todo-cli'"

#### Scenario: Project named `-`
- **WHEN** a client sends `GET /api/v1/projects/-/tasks?project=-&directory=<repo>`
- **THEN** the answer is 404 `project-not-found` "project '-' not found; `factory projects` lists the projects the factory is set up for"

#### Scenario: Task slug from the query
- **WHEN** a client sends `GET /api/v1/projects/-/tasks/-?task=..&directory=<repo>`
- **THEN** the answer is 400 `invalid-input` "task slug must be kebab-case, start with a letter and be at most 50 characters: '..'"

#### Scenario: Relative repository on init
- **WHEN** a client sends `POST /api/v1/projects` with `{"repository": "."}`
- **THEN** the answer is 400 `invalid-input` "`repository` must be an absolute path on the server's machine, not '.'"

### Requirement: Reading requests
Request bodies SHALL be JSON, with unknown fields ignored and an empty or all-whitespace body read as `{}`, except the body of `POST …/attachments`, which is the image's bytes. Boolean query parameters (`waiting`, `open`, `follow`) SHALL default to false. A body, query or path segment that cannot be read SHALL be refused with `invalid-input` (400), the message starting with "invalid body: ", "invalid query: " or "invalid path: ". Bodies over 2 MiB SHALL be refused that way, except on `POST …/attachments`, where bodies over 10 MiB SHALL be.

#### Scenario: Missing field
- **WHEN** a client sends `POST /api/v1/projects/-/tasks?directory=<repo>` with `{}`
- **THEN** the answer is 400 `invalid-input` "invalid body: missing field `description` at line 1 column 2"

#### Scenario: Body too large
- **WHEN** a client sends a body of 2 MiB + 1 byte
- **THEN** the answer is 400 `invalid-input` "invalid body: Failed to buffer the request body: length limit exceeded"

#### Scenario: Image body over 2 MiB
- **WHEN** a client posts a PNG of 3 MiB to `…/tasks/add-due-dates/attachments`
- **THEN** it is attached

#### Scenario: Image body too large
- **WHEN** a client posts a body of 10 MiB + 1 byte to `…/tasks/add-due-dates/attachments`
- **THEN** the answer is 400 `invalid-input` "invalid body: Failed to buffer the request body: length limit exceeded"

#### Scenario: Path not UTF-8
- **WHEN** a client sends `GET /api/v1/projects/-/tasks/%ff`
- **THEN** the answer is 400 `invalid-input` "invalid path: Invalid UTF-8 in `task`"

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

### Requirement: Unknown routes, verbs and methods
A path under `/api` matching no route SHALL be 404 `not-found` "the API has no route <path>"; a task verb not listed SHALL be 404 `not-found` "the API has no verb '<verb>'". A route asked with a method it does not take SHALL be refused with code `not-found` and status 405, "the API has no <METHOD> <path>": the one status that does not follow from the code. `HEAD` SHALL be answered on every `GET` route.

#### Scenario: Unknown route
- **WHEN** a client sends `GET /api/v1/boards`
- **THEN** the answer is 404 "the API has no route /api/v1/boards"

#### Scenario: Unknown verb
- **WHEN** a client posts `…/tasks/y/bogus`
- **THEN** the answer is 404 "the API has no verb 'bogus'"

#### Scenario: Wrong method
- **WHEN** a client sends `DELETE /api/v1/projects`, `GET …/tasks/y/build`, `GET …/tasks/y/bogus` or `POST …/tasks/y/history`
- **THEN** the answer is 405 with code `not-found`, e.g. "the API has no DELETE /api/v1/projects"

### Requirement: Host check
Every request, to the API or the web UI, SHALL be refused before anything is done with `host-not-allowed` (403) unless its `Host` (port and one trailing dot ignored, case-insensitive) is an IPv4 address, a bracketed IPv6 address, `localhost`, or a name in `allowed_hosts` (see `server-runtime`). A request with no `Host` SHALL be let through.

#### Scenario: Unknown name
- **WHEN** a request is sent with `Host: elsewhere.example:7777`
- **THEN** the answer is 403 `host-not-allowed` "this server does not answer to the name 'elsewhere.example': reach it by its IP address, or add the name to `allowed_hosts` under `[server]` in the factory's `server.toml` on the server's machine and start it again"

#### Scenario: Allowed name
- **WHEN** `allowed_hosts` contains `lab` and a request is sent with `Host: lab:7777`
- **THEN** the request is served

#### Scenario: Look-alike names
- **WHEN** the `Host` is `127.0.0.1.elsewhere.example`, `localhost.elsewhere.example`, `[lab]`, `lab..` or empty
- **THEN** the request is refused with `host-not-allowed`

#### Scenario: Rebinding page
- **WHEN** a page reaches the server as `elsewhere.example:7777` with `Origin: http://elsewhere.example:7777` and posts a new task
- **THEN** the answer is 403 `host-not-allowed` and no task is added

### Requirement: Origin check
Requests to any path under `/api` (a path whose first non-empty, non-`.` segment is `api`), whether or not it matches a route, SHALL be let through when they carry no `Origin` and no `Sec-Fetch-Site: cross-site`, or an `Origin` that is allowed: `tauri://localhost`, `http://tauri.localhost`, `https://tauri.localhost`, `http://localhost:1420`, `http://127.0.0.1:1420`, an `allowed_origins` entry (trailing `/` ignored), or one whose host and port equal the request's `Host`, whatever the scheme. Others SHALL be refused before the route is looked at with `origin-not-allowed` (403).

#### Scenario: Desktop app
- **WHEN** a request to `/api/v1/version` carries `Origin: tauri://localhost`
- **THEN** it is 200

#### Scenario: Server's own page
- **WHEN** a request carries an `Origin` of `http://<the address it was sent to>`
- **THEN** it is served

#### Scenario: Configured origin
- **WHEN** `allowed_origins` is `["https://lab.example.ts.net/"]` and a request carries `Origin: https://lab.example.ts.net`
- **THEN** it is served

#### Scenario: Unknown origin
- **WHEN** a page of `https://elsewhere.example` posts a new task
- **THEN** the answer is 403 `origin-not-allowed` "a page of 'https://elsewhere.example' may not call this server: to let it, add the origin to `allowed_origins` under `[server]` in the factory's `server.toml`" and no task is added

#### Scenario: Cross-site request without Origin
- **WHEN** a request carries `Sec-Fetch-Site: cross-site` and no `Origin`
- **THEN** the answer is 403 `origin-not-allowed` "a page of another site may not call this server"

#### Scenario: Same-site browser request
- **WHEN** a request carries `Sec-Fetch-Site` `same-origin`, `same-site` or `none` and no `Origin`
- **THEN** it is served

#### Scenario: Unknown origin on a route the API does not have
- **WHEN** a page of `https://elsewhere.example` sends `GET /api/v1/bogus`, `GET /api/v2/version` or `GET //api/v1/version`
- **THEN** the answer is 403 `origin-not-allowed`, not 404 `not-found`

#### Scenario: Allowed origin on a route the API does not have
- **WHEN** a request to `/api/v1/bogus` carries `Origin: tauri://localhost`
- **THEN** the answer is 404 `not-found` "the API has no route /api/v1/bogus"

#### Scenario: Web UI is not checked
- **WHEN** a request for `/` carries `Origin: https://elsewhere.example`
- **THEN** the web UI's page is served

### Requirement: CORS headers
Answers to a request from an allowed origin SHALL carry `Access-Control-Allow-Origin: <that origin>` (never `*`) and `Vary: origin`. A preflight (`OPTIONS` with `Access-Control-Request-Method`) from an allowed origin SHALL be answered 204 with `Access-Control-Allow-Methods: GET, POST, DELETE`, `Access-Control-Allow-Headers: content-type` and `Access-Control-Max-Age: 600`.

#### Scenario: Allowed preflight
- **WHEN** an `OPTIONS` request to `/api/v1/projects/-/tasks` carries `Origin: http://localhost:1420` and `Access-Control-Request-Method: POST`
- **THEN** the answer is 204 with `Access-Control-Allow-Origin: http://localhost:1420`, `Access-Control-Allow-Methods: GET, POST, DELETE` and `Access-Control-Allow-Headers: content-type`

#### Scenario: Preflight from an unknown origin
- **WHEN** an `OPTIONS` preflight carries `Origin: https://elsewhere.example`
- **THEN** the answer is 403 without `Access-Control-Allow-Origin`

#### Scenario: Allowed read
- **WHEN** a `GET /api/v1/version` carries `Origin: tauri://localhost`
- **THEN** the answer carries `Access-Control-Allow-Origin: tauri://localhost`

### Requirement: Attachment routes
The API SHALL have, relative to `/api/v1/projects/{p}/tasks/{t}`: `POST /attachments`, whose body is the image's bytes, whose `Content-Type` header is its media type and whose `name` query is the name it was given (`image` when absent), answering the attachment `{name, media_type, bytes, path}`; `GET /attachments/{name}`, answering the image's bytes with its media type as `Content-Type`; and `DELETE /attachments/{name}`, removing the image of a backlog task and answering the attachment removed `{name, media_type, bytes, path}`. Refusals SHALL be JSON as for every route (see `task-attachments`).

#### Scenario: Upload a screenshot
- **WHEN** a client posts the bytes of a PNG to `…/tasks/add-due-dates/attachments?name=screenshot.png` with `Content-Type: image/png`
- **THEN** the answer is 200 with `{"name": "01-screenshot.png", "media_type": "image/png", "bytes": <n>, "path": "<absolute path>"}`
- **AND** a `changed` event is published for the task

#### Scenario: Upload without a media type
- **WHEN** a client posts bytes to `…/attachments` with no `Content-Type`
- **THEN** the answer is 400 `invalid-input` "an image must be PNG, JPEG, GIF or WebP, not ''"

#### Scenario: Read an image
- **WHEN** a client sends `GET …/tasks/add-due-dates/attachments/01-screenshot.png`
- **THEN** the answer is 200 with the image's bytes and `Content-Type: image/png`

#### Scenario: Unknown image
- **WHEN** a client sends `GET …/tasks/add-due-dates/attachments/09-nothing.png`
- **THEN** the answer is 404 `attachment-not-found`

#### Scenario: Remove an image
- **WHEN** a client sends `DELETE …/tasks/add-due-dates/attachments/01-screenshot.png` for a backlog task
- **THEN** the answer is 200 with `{"name": "01-screenshot.png", "media_type": "image/png", "bytes": <n>, "path": "<absolute path>"}`
- **AND** a `changed` event is published for the task

#### Scenario: Remove past the backlog
- **WHEN** a client sends `DELETE …/attachments/01-screenshot.png` for a task in planning
- **THEN** the answer is 409 `illegal-move` "cannot remove images from a task in planning"

### Requirement: Project activity route
`GET /api/v1/projects/{p}/activity` SHALL answer `{entries}`, the project's activity (see `task-timeline`), each entry `{task, title, entry}`, `entry` a timeline entry as `GET …/timeline` has it. Its `limit` and `before` queries SHALL be passed to the activity as given; a `limit` that is not a whole number SHALL be refused with `invalid-input` and a message starting with "invalid query: ".

#### Scenario: Activity of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/activity?limit=2`
- **THEN** the answer is 200 with `{"entries": [...]}`, at most two entries, newest first, each `{task, title, entry: {kind, at, phase, …}}`

#### Scenario: Limit that is not a number
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/activity?limit=many`
- **THEN** the answer is 400 `invalid-input` with a message starting with "invalid query: "

### Requirement: Project archive route
`GET /api/v1/projects/{p}/archive` SHALL answer the project's archived list `{tasks, counts, more}` (see `task-lifecycle`). Its `search`, `outcome`, `sort`, `offset` and `limit` queries SHALL be passed to the list as given; an `offset` or `limit` that is not a whole number SHALL be refused with `invalid-input` and a message starting with "invalid query: ".

#### Scenario: Archive of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?outcome=cancelled&limit=1`
- **THEN** the answer is 200 with `{"tasks": [...], "counts": {...}, "more": ...}`, at most one task, each `{slug, number, title, description, outcome: "cancelled", pull_request_url, closed_at, cost_usd, agent_seconds}`

#### Scenario: Sorted by cost
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive?sort=cost`
- **THEN** the archived tasks are answered most expensive first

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

### Requirement: Project archive stats route
`GET /api/v1/projects/{p}/archive/stats` SHALL answer the project's archive stats `{tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase}` (see `task-lifecycle`), dollars as numbers.

#### Scenario: Stats of a project
- **WHEN** a client sends `GET /api/v1/projects/todo-cli/archive/stats`
- **THEN** the answer is 200 with `{"tasks_merged": …, "spent_usd": …, "median_agent_seconds": …, "median_cost_usd": …, "cost_by_phase": {"planning": …, "building": …, "verification": …, "publishing": …, "review": …}}`

#### Scenario: Unknown project
- **WHEN** a client sends `GET /api/v1/projects/nowhere/archive/stats`
- **THEN** the answer is the same error `GET /api/v1/projects/nowhere/archive` gives

### Requirement: Where a task's plan was read
`GET …/tasks/{t}/plan` SHALL answer `{slug, files: [{path, content}], source?}`, each `path` relative to the folder read. `source` SHALL be `{folder, branch?}` for a plan read elsewhere than the task's plan folder in its worktree, `folder` relative to the repository root and `branch` absent when read in the worktree. A plan read from the worktree's plan folder, or no plan, SHALL have no `source`.

#### Scenario: Live plan
- **WHEN** a client reads `…/plan` of a building task whose worktree has `openspec/changes/add-due-dates/proposal.md`
- **THEN** the answer is `{"slug": "add-due-dates", "files": [{"path": "proposal.md", …}]}` with no `source`

### Requirement: Archived plan in the worktree
With no file in the task's plan folder in its worktree, `GET …/plan` SHALL read the change's archive in the worktree: the newest folder `archive/<date>-<slug>/` beside the plan folder.

#### Scenario: Archived in the worktree
- **WHEN** the worktree of a task in merging has no `openspec/changes/add-due-dates/` but has `openspec/changes/archive/2026-12-07-add-due-dates/proposal.md`
- **THEN** the answer lists `proposal.md` with `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates"}`

### Requirement: Committed plan of an ended task
For a closed or cancelled task without a worktree, `GET …/plan` SHALL read, with git in the main checkout, the change's archive on the project's base branch (`origin/<base>` first, else `<base>`), else the plan folder on the task's own branch. Nothing found, and a git read that fails, SHALL answer `files: []` without `source`. No git command SHALL run for any other task.

#### Scenario: Merged task
- **WHEN** a closed task without a worktree is read and `main` has `openspec/changes/archive/2026-12-07-add-due-dates/tasks.md` committed
- **THEN** the answer lists `tasks.md` with its committed content and `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates", "branch": "main"}`

#### Scenario: Cancelled task with its branch kept
- **WHEN** a cancelled task without a worktree is read, no archive of it is on the base branch, and its branch `add-due-dates` has `openspec/changes/add-due-dates/proposal.md`
- **THEN** the answer lists `proposal.md` with `"source": {"folder": "openspec/changes/add-due-dates", "branch": "add-due-dates"}`

#### Scenario: Nothing found
- **WHEN** a closed task's change is neither on the base branch nor on a branch of its own
- **THEN** the answer is `{"slug": "add-due-dates", "files": []}`

#### Scenario: Backlog task
- **WHEN** a client reads `…/plan` of a backlog task without a worktree
- **THEN** the answer is `files: []` and no git command is run

### Requirement: Fetch for a task merged since the last fetch
When none of the references read for an ended task's committed plan has it, `GET …/plan` SHALL fetch `origin <base>` in the main checkout and look for the archive on `origin/<base>` again; a fetch that fails (no `origin`, no network) SHALL count as nothing found.

#### Scenario: Merged since the last fetch
- **WHEN** a closed task without a worktree and without its branch is read, `origin`'s `main` has `openspec/changes/archive/2026-12-07-add-due-dates/tasks.md` but the main checkout has not fetched it yet
- **THEN** the answer lists `tasks.md` with `"source": {"folder": "openspec/changes/archive/2026-12-07-add-due-dates", "branch": "main"}`

#### Scenario: No remote to fetch
- **WHEN** a closed task's change is on no local reference and the main checkout has no `origin`
- **THEN** the answer is `files: []` without `source`, not an error

### Requirement: Branch a cancel kept
A task as the API answers it (`GET …/tasks/{t}`, the task list, and a command's answer) SHALL carry `kept_branch`, the name of the task's branch, when the task is cancelled and its cancel removed its worktree and kept its branch: it was cancelled from a phase that has a worktree. Otherwise `kept_branch` SHALL be absent. It SHALL be read from the task's history, so a task cancelled before this field existed has it too.

#### Scenario: Cancelled while building
- **WHEN** a client reads a task that was cancelled from building
- **THEN** the task has `"kept_branch": "add-due-dates"` while its `worktree` and `branch` are null

#### Scenario: Cancelled in the backlog
- **WHEN** a client reads a task that was cancelled from the backlog
- **THEN** the task has no `kept_branch`

#### Scenario: Merged task
- **WHEN** a client reads a closed task
- **THEN** the task has no `kept_branch`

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
