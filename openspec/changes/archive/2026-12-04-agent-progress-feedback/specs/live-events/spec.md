## MODIFIED Requirements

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

### Requirement: Log stream format
`GET /api/v1/projects/{p}/tasks/{t}/logs?follow=true` SHALL stream a session log of the task as Server-Sent Events from its first line: one unnamed message per line whose `data` is the line with carriage returns removed, then a last message named `end` whose data is `end`.

#### Scenario: Session over
- **WHEN** a task's newest log is `20260102T000000Z-building.jsonl` containing `one\ntwo\n` and no session is at work
- **THEN** following sends `data: one`, `data: two`, then `event: end` with `data: end`

## ADDED Requirements

### Requirement: Event kinds
An event's `kind` SHALL be one of `changed`, `waits-on-human`, `agent-started`, `agent-finished` and `run-failed`. `run-failed` SHALL name the task whose run the scheduler could not start or that ended in an error; the reason is the task's `problem`.

#### Scenario: Run failed
- **WHEN** the scheduler records "task 'a-nowhere' has no worktree to work in" for `a-nowhere` of `todo-cli`
- **THEN** listeners receive `{"project": "todo-cli", "task": "a-nowhere", "kind": "run-failed"}` after its `changed`
