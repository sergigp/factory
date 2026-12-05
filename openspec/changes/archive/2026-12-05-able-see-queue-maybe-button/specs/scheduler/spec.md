## MODIFIED Requirements

### Requirement: Queue order
The queue SHALL list first the tasks placed by a move (see "Move a task in the queue"), in the order the last moves left them, then every other queued task ordered by the time it last changed (`updated_at`), oldest first, then by project name, then by task slug; a task whose `updated_at` is not an RFC 3339 time SHALL sort first among those. Passes SHALL start tasks in this order.

#### Scenario: Oldest waiting task goes first
- **WHEN** tasks `a-newest` (changed 1 s ago), `b-oldest` (3 s ago) and `c-older` (2 s ago) wait, none was moved, and `max_agents` is 2
- **THEN** `b-oldest` and `c-older` are started and `a-newest` stays queued

#### Scenario: Moved tasks go first
- **WHEN** `a-first` (changed 3 s ago), `b-second` (2 s ago) and `c-third` (1 s ago) wait, `c-third` is moved to position 0, and `max_agents` is 1
- **THEN** the queue is `c-third`, `a-first`, `b-second` and a pass starts `c-third`

#### Scenario: Task joining after a move
- **WHEN** `c-third` was moved to position 0 of `a-first`, `b-second`, `c-third`, and then `d-old`, changed before all of them, starts waiting on an agent
- **THEN** the queue is `c-third`, `a-first`, `b-second`, `d-old`

### Requirement: Pauses persist across restarts
The scheduler SHALL save its pauses, its usage limit wait and its queue order to `scheduler.json` in the factory's home before they take effect, written whole and atomically, and a starting server SHALL restore them; no file SHALL mean nothing is paused, nothing waited for and no task moved, a file without `usage_limit_resets_at` (as written by earlier versions) SHALL mean no wait, and a file without `queue_order` SHALL mean no task moved. `queue_order` SHALL be written only when some task holds a moved place, as an array of `{project, task}` in queue order. A file that cannot be read or parsed SHALL make the server fail to start with "could not read <path>". A pause or a move that cannot be saved SHALL fail the request and not take effect.

#### Scenario: Restart while paused
- **WHEN** the scheduler is paused for `api` and for everything, and the server is restarted
- **THEN** the restarted scheduler reports `paused: true` and `paused_projects: ["api"]` and starts no agent

#### Scenario: Saved file contents
- **WHEN** the scheduler is paused for everything and for `api`, and no task was moved
- **THEN** `scheduler.json` contains pretty-printed JSON `{"paused": true, "paused_projects": ["api"]}` (two-space indent, names sorted) followed by a newline

#### Scenario: Restart while waiting for the usage limit
- **WHEN** the scheduler waits for the usage limit until 2026-12-04T19:30:00Z and the server is restarted before then
- **THEN** `scheduler.json` has `"usage_limit_resets_at": "2026-12-04T19:30:00Z"`, and the restarted scheduler reports it and starts no agent from the queue

#### Scenario: Restart after a move
- **WHEN** `b-second` was moved ahead of `a-first` in project `todo-cli` and the server is restarted while both still wait
- **THEN** `scheduler.json` has `"queue_order": [{"project": "todo-cli", "task": "b-second"}, {"project": "todo-cli", "task": "a-first"}]` and the restarted scheduler lists `b-second` before `a-first`

## ADDED Requirements

### Requirement: Move a task in the queue
A request to move a queued task to a 0-based `position` SHALL take the queue as the scheduler status lists it, across every project, take the task out and put it back at `position`, or last when `position` is past the end, and keep that whole order as the queue order. It SHALL be refused with `not-found` "task '<task>' of '<project>' is not in the queue" when the task is not in the queue (unknown, running, or not waiting on an agent), changing nothing. Paused tasks and tasks with a problem SHALL be movable. Once saved, the server SHALL publish `changed` for the moved task (see `live-events`) and answer with the scheduler status.

#### Scenario: Move a task up
- **WHEN** the queue is `a-first`, `b-second`, `c-third` and a client moves `c-third` to position 1
- **THEN** the answer's `queue` is `a-first`, `c-third`, `b-second`
- **AND** `changed` is published for `c-third`

#### Scenario: Move past the end
- **WHEN** the queue is `a-first`, `b-second` and a client moves `a-first` to position 9
- **THEN** the answer's `queue` is `b-second`, `a-first`

#### Scenario: Move a task that is not queued
- **WHEN** a client moves a task an agent is running
- **THEN** the request fails with `not-found` and the queue is unchanged

#### Scenario: Move that cannot be saved
- **WHEN** `scheduler.json` cannot be written and a client moves a task
- **THEN** the request fails and the queue keeps its earlier order

### Requirement: A moved place lasts while the task is queued
A task's moved place SHALL be forgotten as soon as a run takes it (from the queue or by `run`), and whenever the scheduler reads the tasks and finds it no longer waiting on an agent or held by another process. When the task waits on an agent again, it SHALL join the queue by the usual order. Forgetting a place SHALL be saved to `scheduler.json`; one that cannot be saved SHALL still hold, said on the error stream.

#### Scenario: Started task loses its place
- **WHEN** `b-second` is moved ahead of `a-first`, `max_agents` is 1, a pass starts `b-second`, and its run fails so it waits on an agent again
- **THEN** the queue lists `a-first` before `b-second`

#### Scenario: Task waiting on a human loses its place
- **WHEN** a moved task is blocked waiting on a human and the scheduler status is read
- **THEN** `scheduler.json` no longer lists it in `queue_order`
