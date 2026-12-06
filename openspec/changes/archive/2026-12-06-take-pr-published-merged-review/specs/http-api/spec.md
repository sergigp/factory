## MODIFIED Requirements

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
