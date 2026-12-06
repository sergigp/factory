# live-events Specification

## Purpose
What the factory server streams to its clients as Server-Sent Events: the stream of what changed (for every task, or for one task) and the stream of an agent session's log lines.
The routes' host and origin checks are `http-api`; what the commands and runs do is `task-lifecycle`, `scheduler` and `agent-runs`.

## Requirements

### Requirement: Event stream
`GET /api/v1/events` SHALL answer a Server-Sent Events stream (`text/event-stream`) of every event published from the moment the client connects; earlier events SHALL NOT be replayed. Each event SHALL be an unnamed message whose `data` is `{"project": "<name>", "task": "<slug>" | null, "kind": "<kind>"}`, `kind` being `changed`, `waits-on-human`, `agent-started` or `agent-finished`. The stream SHALL send keep-alive messages (see Keep-alive messages).

#### Scenario: Event after a command
- **WHEN** a client listens to `/api/v1/events` and another client builds task `add-due-dates` of project `repository`
- **THEN** the listener receives `data: {"project":"repository","task":"add-due-dates","kind":"changed"}`

### Requirement: Slow listeners
A listener that falls more than 256 events behind SHALL lose the oldest events silently and keep receiving the newer ones; the stream SHALL NOT be closed for it.

#### Scenario: Listener falls behind
- **WHEN** more than 256 events are published while a listener reads none
- **THEN** the listener later receives only the newest events, without an error message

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

### Requirement: Events after commands
After every API command that succeeds, the server SHALL publish `changed` for the task the command named, or else the task its answer shows (the new task for `add`), or else with `task: null` (`init`); then `waits-on-human` if the command made the task's next move a human's when it was someone else's before. A task created waiting on a human SHALL only get `changed`. Refused commands, queries, pause and resume SHALL publish nothing.

#### Scenario: Advance leaves the task to a human
- **WHEN** a task in planning that reported `done` is advanced to `ready-to-build`
- **THEN** listeners receive `changed` then `waits-on-human` for the task

#### Scenario: Refused command
- **WHEN** `build` is refused for a backlog task and then another task is cancelled
- **THEN** the only event is `changed` for the cancelled task

### Requirement: Events of agent runs
A scheduler run SHALL publish for its task `changed` then `agent-started` when it starts an agent's session, and when the session's phase ends `agent-finished`, `changed`, then `waits-on-human` if the task's next move is now a human's and that was not already announced. A run that fails after holding the task (preflight included) SHALL publish `agent-finished` if a session was at work, then `changed`, then `run-failed` when the scheduler records a problem for the task (see `scheduler`).

#### Scenario: Agent leaves its task to a human
- **WHEN** a task is run and its agent leaves it blocked on a question without calling the API
- **THEN** the events are `changed`, `agent-started`, `agent-finished`, `changed`, `waits-on-human`

#### Scenario: Agent cannot be started
- **WHEN** a queued task's agent command is missing
- **THEN** the events for that task are `changed` then `run-failed`

#### Scenario: Failing task then next task
- **WHEN** a queued task with no worktree fails and the next task runs
- **THEN** the failing task gets `changed` then `run-failed`, and the next task gets `changed`, `agent-started`, `agent-finished`, `changed`, `waits-on-human`

#### Scenario: Run stopped before starting an agent
- **WHEN** a run is paused or stopped while it checks its preflight
- **THEN** no event is published for it

#### Scenario: Project not ready at the preflight
- **WHEN** a queued task's run finds its project not ready
- **THEN** no `run-failed` is published for it

#### Scenario: Run asked for refused before it holds the task
- **WHEN** a task that waits for an answer is run by name and refused
- **THEN** the caller gets the error and no event is published for it

### Requirement: waits-on-human said once
`waits-on-human` SHALL be published once each time a task's next move becomes a human's, whoever made it so. When an agent leaves its task to a human through the API (`report … needs-human`), the command SHALL say it and the end of the session SHALL NOT say it again. Once the task's next move stops being a human's, the next time it becomes one SHALL be said again.

#### Scenario: Agent reports needs-human through the API, twice
- **WHEN** a task is run, its agent reports `needs-human` through the API, a human answers, the task is run again and its agent again reports `needs-human`, and a human answers again
- **THEN** each run produces `changed`, `agent-started`, `changed`, `waits-on-human`, `agent-finished`, `changed`
- **AND** each answer produces only `changed`

### Requirement: Log stream format
`GET /api/v1/projects/{p}/tasks/{t}/logs?follow=true` SHALL stream a session log of the task as Server-Sent Events from its first line: one unnamed message per line whose `data` is the line with carriage returns removed, then a last message named `end` whose data is `end`.

#### Scenario: Session over
- **WHEN** a task's newest log is `20260102T000000Z-building.jsonl` containing `one\ntwo\n` and no session is at work
- **THEN** following sends `data: one`, `data: two`, then `event: end` with `data: end`

### Requirement: Which log is followed
The log followed SHALL be the one named by the `name` query, or else the log of the session at work on the task, or else the newest of the task's logs. A task with no log SHALL be refused with `log-not-found` "task '<slug>' has no log to follow" (404); a named log the task does not have with `log-not-found` "log '<name>' not found for task '<slug>'".

#### Scenario: Named log
- **WHEN** a task has logs `20260101T000000Z-planning.jsonl` (`old\n`) and `20260102T000000Z-building.jsonl`, and a client follows with `name=20260101T000000Z-planning.jsonl`
- **THEN** it receives `data: old` then `event: end`

#### Scenario: No log
- **WHEN** a client follows the log of a task that has none
- **THEN** the answer is 404 `log-not-found` "task 'add-due-dates' has no log to follow"

### Requirement: Following a live log
When the log followed is the one of the session at work, the server SHALL send each new whole line as it is written, checking every 250 ms, and once the session is over send what is left, including a last line with no line break, then `end`. A log that is over SHALL be sent whole, then `end` at once. Following SHALL stop as soon as the client disconnects.

#### Scenario: Session at work
- **WHEN** a session has written `one\n`, a client follows the task's log, and the session then writes `two` (no line break) and ends
- **THEN** the client receives `data: one`, then `data: two`, then `event: end`

### Requirement: Events when a project's readiness changes
When a scheduler pass finds a project's readiness (see `project-readiness`) different from the one the previous pass found, `ready` or any item of `missing`, the server SHALL publish `changed` with that project and `task: null`. The first pass after the server starts SHALL publish nothing for it: a client reads the state first.

#### Scenario: Playbooks declared
- **WHEN** `yarrtube` was not ready and its missing playbooks are then declared and created
- **THEN** within `pass_interval_secs` seconds listeners receive `{"project": "yarrtube", "task": null, "kind": "changed"}`

#### Scenario: Nothing changes
- **WHEN** a project stays not ready for the same reasons across passes
- **THEN** no event is published for it

#### Scenario: One of several items fixed
- **WHEN** a project misses `cargo` and a playbook, and `cargo` is installed
- **THEN** listeners receive `changed` with `task: null` for it, though it is still not ready

### Requirement: Event kinds
An event's `kind` SHALL be one of `changed`, `waits-on-human`, `agent-started`, `agent-finished` and `run-failed`. `run-failed` SHALL name the task whose run the scheduler could not start or that ended in an error; the reason is the task's `problem`.

#### Scenario: Run failed
- **WHEN** the scheduler records "task 'a-nowhere' has no worktree to work in" for `a-nowhere` of `todo-cli`
- **THEN** listeners receive `{"project": "todo-cli", "task": "a-nowhere", "kind": "run-failed"}` after its `changed`

### Requirement: Keep-alive messages
`GET /api/v1/events` and `GET /api/v1/projects/{p}/tasks/{t}/events` SHALL send, after every 15 seconds without sending anything, a message named `keep-alive` whose data is `keep-alive`, so a client can tell a live stream from a dead one. It SHALL NOT be an event: clients reading only unnamed messages never see it. The log stream SHALL NOT send it.

#### Scenario: Nothing happens
- **WHEN** a client listens to `/api/v1/events` and nothing is published for 15 seconds
- **THEN** the client receives `event: keep-alive` then `data: keep-alive`

#### Scenario: Events keep coming
- **WHEN** an event is published every 10 seconds
- **THEN** the client receives the events and no `keep-alive` message

### Requirement: Following the last lines of a log
`GET …/logs?follow=true` SHALL take `tail=N`, a whole number: the stream SHALL then start with only the last N whole lines written so far (all of them when fewer, none for 0), then go on as "Following a live log" says; for a log that is over, its last N lines, then `end`. Without `tail` the log SHALL be sent from its first line.

#### Scenario: Tail of a live log
- **WHEN** a session has written `one\ntwo\nthree\n`, a client follows with `tail=2`, and the session then writes `four\n` and ends
- **THEN** the client receives `data: two`, `data: three`, `data: four`, then `event: end`

#### Scenario: Tail of a log that is over
- **WHEN** a task's newest log is `one\ntwo\n`, no session is at work, and a client follows with `tail=1`
- **THEN** it receives `data: two` then `event: end`
