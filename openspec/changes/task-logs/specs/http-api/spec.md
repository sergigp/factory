# Spec Delta

## MODIFIED Requirements

### Requirement: Task query routes
The API SHALL have these read routes on a task, relative to `/api/v1/projects/{p}/tasks/{t}`: the task itself, `/history`, `/gate`, `/instructions`, `/plan`, `/logs`, `/timeline`, `/questions`, `/findings` and `/events`, all `GET`.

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

#### Scenario: Failing gate is not an error
- **WHEN** a client reads `…/gate` and the `lint` check fails
- **THEN** the answer is 200 with `passed: false` and the check `{"name": "lint", "passed": false, "detail": "`cargo clippy` failed"}`


#### Scenario: Timeline
- **WHEN** a client sends `GET …/timeline`
- **THEN** the answer is `{slug, entries}`, the task's timeline oldest first (see `task-timeline`)
- **AND** for a task that does not exist it is 404 `not-found`
