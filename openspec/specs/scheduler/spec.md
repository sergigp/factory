# scheduler Specification

## Purpose
The factory server's scheduler: it starts an agent for every task whose next move is an agent's, a limited number at a time, starts a named task at once on request (`run`), can be paused for one project or all of them, and remembers its pauses across restarts.
How a run drives a task through its phases is `agent-runs`; the HTTP routes are `http-api`; the events a run emits are `live-events`; the `serve` process and `server.toml` are `server-runtime`.

## Requirements

### Requirement: Automatic start of waiting tasks
In each pass the scheduler SHALL start a run for every eligible task, across every project, until `max_agents` runs are at work, without waiting for the runs it starts. A task SHALL be eligible when its next move is an agent's (`waits_on` = `agent`), no agent runs it (in this server or another process), its project is not paused, its project is ready (see `project-readiness`), and it has no unresolved problem.

#### Scenario: Server starts with a task waiting on an agent
- **WHEN** the server starts and a task is in planning with a worktree and no agent running it
- **THEN** the scheduler starts an agent for it without any client request

#### Scenario: Task waiting on a human is not started
- **WHEN** a pass runs over a project with a task waiting on an agent and a task in `ready-to-build`
- **THEN** only the task waiting on an agent is started

#### Scenario: Task held by another process
- **WHEN** another process holds a task's run lock and a pass runs
- **THEN** the task is neither started nor listed in the queue
- **AND** once the other process releases it, the next pass starts it

#### Scenario: Project not ready
- **WHEN** a task of `yarrtube` waits on an agent and `yarrtube` declares no playbooks, while a task of `todo-cli`, which is ready, also waits
- **THEN** only the `todo-cli` task is started, and nothing is written to the `yarrtube` task

#### Scenario: Project becomes ready
- **WHEN** the missing playbooks of `yarrtube` are declared and created, with no other request
- **THEN** a later pass, at most `pass_interval_secs` seconds later, starts the waiting `yarrtube` task

### Requirement: When passes are made
The scheduler SHALL make a pass when the server starts, after every event the server publishes (see `live-events`), whenever one of its runs ends, after a resume, and every `pass_interval_secs` seconds (see `server-runtime`), so a task freed outside the server is started without waiting for an unrelated event. A pass that fails unexpectedly SHALL be reported on the error stream and SHALL NOT stop later passes.

#### Scenario: A human command leaves a task waiting on an agent
- **WHEN** a client sends `build` for a task in `ready-to-build` and the scheduler has a free place
- **THEN** the `changed` event wakes the scheduler and it starts the building agent without a `run` request

#### Scenario: Task released by another process
- **WHEN** another process holds a task's run lock while the server starts, then releases it, and nothing else happens on the server
- **THEN** the scheduler starts the task's agent within `pass_interval_secs` seconds

#### Scenario: No pass without a reason
- **WHEN** nothing happens on the server
- **THEN** the scheduler makes only its timed passes, and with no task waiting on an agent they start no agent and emit no event

### Requirement: Concurrency limit
The scheduler SHALL have at most `max_agents` runs at work before it stops taking tasks from the queue (`max_agents` from `server.toml`, see `server-runtime`). Runs started by name (`run`) SHALL take a place too: they jump the queue, they do not add a place, so while they work fewer tasks are taken from the queue. They SHALL never be refused for lack of a place. When a run ends, its place SHALL be given back and another pass made.

#### Scenario: More waiting tasks than places
- **WHEN** three tasks wait on an agent and `max_agents` is 2
- **THEN** two runs start and the third task stays in the queue
- **AND** once a run ends, the next pass starts the third task

#### Scenario: A run by name takes a place
- **WHEN** `max_agents` is 1, a client runs `c-asked`, and `a-first` waits on an agent
- **THEN** a pass leaves `a-first` queued while `c-asked` runs
- **AND** once `c-asked`'s run ends, the next pass starts `a-first`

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

### Requirement: Pausing
The scheduler SHALL be pausable for every project (no project named) or for one project by name. While a project is paused, by name or because everything is, no agent SHALL be started for it from the queue; agents at work SHALL finish their current phase, and their run SHALL end before starting the next phase's agent. Once a pause request has answered, no agent SHALL start for what it paused. Pausing SHALL answer with the scheduler status.

#### Scenario: Pause one project
- **WHEN** project `api` is paused
- **THEN** no agent is started for `api` tasks and tasks of other projects keep being started

#### Scenario: Pause everything
- **WHEN** the scheduler is paused with no project named
- **THEN** the answer has `paused: true` and every queued task shows `paused: true`
- **AND** no agent is started from the queue

#### Scenario: Agent at work when paused
- **WHEN** a building agent is at work, the scheduler is paused, and the agent then reports `done`
- **THEN** the task advances to `verification`, no verification agent is started, and the task is queued as paused

#### Scenario: Run getting ready when paused
- **WHEN** a run is still checking its preflight and the scheduler is paused
- **THEN** the pause answers `paused: true`, no agent is started, the task is unchanged and no event is emitted

### Requirement: Resuming
The scheduler SHALL be resumable for every project or for one project by name. Resuming everything SHALL clear the global pause, every per-project pause and the usage limit wait; resuming one project SHALL clear only its per-project pause, so it stays paused while everything is. Resuming SHALL forget the problems of the tasks it resumes, make a pass, and answer with the scheduler status.

#### Scenario: Resume everything after pausing by name too
- **WHEN** the scheduler was paused for everything and for `api` by name, then resumed with no project named
- **THEN** `paused` is `false`, `paused_projects` is empty and waiting tasks are started

#### Scenario: Resume one project while everything is paused
- **WHEN** everything is paused and `api` is resumed by name
- **THEN** `api` stays paused

#### Scenario: Resume everything while waiting for the usage limit
- **WHEN** the scheduler waits for the usage limit and is resumed with no project named
- **THEN** `usage_limit_resets_at` is null and waiting tasks are started

### Requirement: Pause or resume of an unknown project
Pausing a project the factory is not set up for SHALL be refused with `project-not-found` and change nothing. Resuming an unknown project SHALL be refused with `project-not-found`, unless that name is currently paused by name, in which case it SHALL be resumed.

#### Scenario: Pause unknown project
- **WHEN** a client pauses project `api` and no project `api` exists
- **THEN** the request fails with `project-not-found` "project 'api' not found; `factory projects` lists the projects the factory is set up for"
- **AND** the scheduler status is unchanged

#### Scenario: Resume unknown project
- **WHEN** a client resumes project `api`, which does not exist and is not paused by name
- **THEN** the request fails with `project-not-found`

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

### Requirement: Run a task now
A request to run a named task SHALL start its agent at once: ahead of the queue, past `max_agents`, and whatever is paused; that run SHALL be driven through its phases even while its project is paused. It SHALL answer with the task's status (`agent_running: true`) once the run holds the task and its preflight passed, before the agent ends. A successful run SHALL clear the task's recorded problem.

#### Scenario: Run ahead of the queue past the limit
- **WHEN** `max_agents` is 1, `a-first` is running from the queue, and a client runs `c-asked`
- **THEN** both `a-first` and `c-asked` are running and `b-second` stays queued

#### Scenario: Run while paused
- **WHEN** the scheduler is paused and a client runs a task waiting on an agent
- **THEN** the agent is started and the answer is the task with `agent_running: true`

### Requirement: Run refusals
A run request SHALL be refused, starting nothing and leaving the task unchanged, when the task cannot be driven by an agent now, is already being driven, its project is not ready, or the server is stopping.

#### Scenario: Refusal codes
- **WHEN** a client runs a task that is invalid, unknown, blocked, in a phase no agent works in, already running, in a project that is not ready, or the server is stopping
- **THEN** the request fails respectively with `invalid-input` (bad slug), `project-not-found` or `not-found`, `blocked` "task is blocked: <reason>", `no-agent-works` "no agent works in <phase>: there is nothing to run", `already-running` "an agent is already running task '<slug>'", `project-not-ready` "project '<project>' is not ready: <missing>", or `server-stopping` "the factory server is stopping: it starts no agent"

#### Scenario: Run a task already running
- **WHEN** a client runs a task whose agent is at work, here or in another process
- **THEN** the request fails with `already-running` and the running agent is unaffected

#### Scenario: Run a task whose agent command is missing
- **WHEN** a client runs a task of `todo-cli` and the agent's command cannot be found
- **THEN** the request fails with `project-not-ready` "project 'todo-cli' is not ready: the agent's command `claude` was not found; install it, or set `command` under [agent] in the config"

### Requirement: Tasks that cannot start
When a run picked from the queue fails (preflight or error), the scheduler SHALL record the error message as the task's `problem`, keep the task queued with it, publish `run-failed` for it (see `live-events`), and go on with the other tasks. It SHALL NOT start that task from the queue again until the task changes, its project or everything is resumed, or it is run by name. No problem SHALL be recorded when the task was already running elsewhere, the server was stopping, or the run failed because its project is not ready: the project's readiness decides when the task is started again, and the task shows the `project-not-ready` message as its `problem` meanwhile (see `task-lifecycle`).

#### Scenario: Task without a worktree in the queue
- **WHEN** `a-nowhere` (no worktree) and `b-next` wait and `max_agents` is 1
- **THEN** `b-next` is started and `a-nowhere` is listed with problem "task 'a-nowhere' has no worktree to work in"
- **AND** further passes, even after other tasks change, do not try `a-nowhere` again

#### Scenario: Failing task changes
- **WHEN** a task with a problem is changed
- **THEN** the next pass starts it again

#### Scenario: Resume retries failing tasks
- **WHEN** a task with a problem is fixed and the scheduler or its project is resumed
- **THEN** the task is started again

#### Scenario: Project stops being ready during a pass
- **WHEN** a pass started a run and the run's preflight then finds the project not ready
- **THEN** no problem is recorded for the task and no `run-failed` is published, and it is started by the first pass that finds the project ready

### Requirement: Scheduler status
The scheduler status SHALL be `{max_agents, paused, paused_projects, usage_limit_resets_at, claude_usage, running, queue}`: `paused` for every project; `paused_projects` sorted; `usage_limit_resets_at` the end of the usage limit wait as RFC 3339 UTC with `Z` while it lasts, else null; `claude_usage` the Claude usage as the agents' logs last said it (see "Claude usage from the agents' logs"), else null; `running` the tasks it drives as `{project, task, log}`; `queue` the tasks waiting on an agent that it does not drive, in queue order, as `{project, task, waiting_since, paused, problem}`. A queued task of a project that is not ready SHALL show as `problem` the `project-not-ready` message, unless it has a problem of its own.

#### Scenario: Status while busy
- **WHEN** `b-oldest` and `c-older` run and `a-newest` waits, with `max_agents` 2, and no agent log said the usage yet
- **THEN** status is `max_agents: 2`, `paused: false`, `paused_projects: []`, `usage_limit_resets_at: null`, `claude_usage: null`, `running` lists both with `log` set to their session log's file name, and `queue` lists `a-newest` with `waiting_since` its `updated_at`, `paused: false` and `problem: null`

#### Scenario: Between two sessions
- **WHEN** a run is checking a gate between two phases
- **THEN** its `running` entry has `log: null`

#### Scenario: Queued in a project that is not ready
- **WHEN** a task of `yarrtube` waits on an agent and `yarrtube` declares no playbook for publishing
- **THEN** its queue entry has `problem` "project 'yarrtube' is not ready: no playbook declared for publishing; set `playbook` under [publishing] in the config"

### Requirement: Unreadable tasks
When the tasks cannot be read, the scheduler SHALL start nothing, the status SHALL fail with `internal`, and the server SHALL say on its error stream, once per distinct reason, "factory server: the scheduler starts no agent: it cannot read the tasks: <reason>", then "factory server: the scheduler can read the tasks again" once they can.

#### Scenario: Unreadable factory home
- **WHEN** the factory home is a file instead of a directory
- **THEN** status fails with code `internal` and no agent is started

### Requirement: Scheduler on server stop and restart
When the server stops, the scheduler SHALL stop starting agents for good, wait up to 5 seconds for runs already allowed to start an agent, stop every agent at work, and wait up to 15 seconds for the runs to end. Tasks whose agents were stopped SHALL stay in their phase, so a restarted server picks them up from the queue. Tasks still driven after the wait SHALL be named on the error stream.

#### Scenario: Stopped scheduler
- **WHEN** the scheduler is stopped and then a pass runs and a client runs a task
- **THEN** no agent is started and the run fails with `server-stopping` "the factory server is stopping: it starts no agent"

#### Scenario: Stop while a run is getting ready
- **WHEN** the server stops while a run is checking its preflight
- **THEN** no agent is started, the task is unchanged and no event is emitted

#### Scenario: Runs left behind
- **WHEN** a run is still checking a gate after the wait
- **THEN** the server prints "factory server: stopped while still driving <project>/<task>: a gate's checks may still be running for them" on standard error

### Requirement: Waiting for the usage limit to reset
When a run's phase ends with a session that hit the usage limit (see `agent-runs`), the scheduler SHALL wait until the reset time, or 15 minutes from then when it is unknown or not in the future, keeping a wait already set that ends later. While it waits, no agent SHALL start from the queue and a queue run SHALL end before its next phase's agent, as when paused; a run asked for by name SHALL not be held. The first pass after the wait's end starts the queue again.

#### Scenario: Limit reached
- **WHEN** `a-first` and `b-second` wait with `max_agents` 1, and `a-first`'s planning agent hits the usage limit with reset time 2026-12-04T19:30:00Z, an hour from now
- **THEN** `a-first` is unchanged and queued again, `b-second` is not started, and the status has `usage_limit_resets_at` "2026-12-04T19:30:00Z"

#### Scenario: Reset time unknown
- **WHEN** an agent hits the usage limit with no reset time at 2026-12-04T18:00:00Z
- **THEN** the status has `usage_limit_resets_at` "2026-12-04T18:15:00Z"

#### Scenario: Limit reset
- **WHEN** the saved wait ends at a time already past and a task waits on an agent
- **THEN** a pass starts it and the status has `usage_limit_resets_at` null

#### Scenario: Run by name while waiting
- **WHEN** the scheduler waits for the usage limit and a client runs a task waiting on an agent
- **THEN** its agent is started

### Requirement: Saving the usage limit wait
The usage limit wait SHALL be saved as the pauses are (see "Pauses persist across restarts"). A wait that cannot be saved SHALL still hold, and the server SHALL say on its error stream "factory server: could not save the usage limit wait: <reason>".

#### Scenario: Wait that cannot be saved
- **WHEN** an agent hits the usage limit and `scheduler.json` cannot be written
- **THEN** the error stream has "factory server: could not save the usage limit wait: <reason>" and no agent starts from the queue until the reset time

### Requirement: Cancelling a task the scheduler drives
When a task is cancelled (`POST …/cancel`), the scheduler SHALL, before the cancel is made, let its run start no further agent, stop the session at work on it if there is one (see `agent-runs`, "Stopping one task's agent"), and wait up to 10 seconds for that session to end. Until the cancel has answered it SHALL start no run for the task, from the queue or by name. The stopped run SHALL record no `problem` and publish no `run-failed`.

#### Scenario: Cancel while the agent works
- **WHEN** the scheduler's agent is at work on `add-due-dates` and a client cancels it
- **THEN** the agent is stopped, the cancel answers with the task `cancelled`, and the scheduler status no longer lists `add-due-dates` as running nor queued
- **AND** no `run-failed` event is published and the task has no `problem`

#### Scenario: Cancel between two phases
- **WHEN** a run of `add-due-dates` is checking a gate (no session at work) and a client cancels it
- **THEN** the cancel goes on at once and the run starts no further agent for the task

#### Scenario: No restart during the cancel
- **WHEN** the stopped run ends before the cancel has recorded the task, and a pass is made or a client runs the task meanwhile
- **THEN** the pass starts no agent for it, and the run by name fails with `already-running`

#### Scenario: Cancel of a task the scheduler does not drive
- **WHEN** a client cancels a task no agent runs
- **THEN** nothing is stopped and the cancel behaves as without the scheduler

### Requirement: Cancel refused after its agent was stopped
When a cancel that stopped a session is refused (e.g. `work-would-be-lost`), the scheduler SHALL record for the task the problem "the agent was stopped for a cancel that was refused: <refusal message>", so it is not started from the queue again until the task changes, it or everything is resumed, or it is run by name (see "Tasks that cannot start").

#### Scenario: Refused for uncommitted work
- **WHEN** the agent of `add-due-dates` is at work, its worktree has 3 uncommitted files, and a client cancels it without `force`
- **THEN** the cancel fails with `work-would-be-lost`, the agent is stopped, the task stays in its phase
- **AND** its `problem` is "the agent was stopped for a cancel that was refused: the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force", and later passes start no agent for it

#### Scenario: Forced cancel after the refusal
- **WHEN** the same task is then cancelled with `force`
- **THEN** the task is `cancelled` and the worktree is removed with its files

#### Scenario: Refused cancel that stopped nothing
- **WHEN** a cancel of a task no agent runs is refused
- **THEN** no problem is recorded for the task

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

### Requirement: Claude usage from the agents' logs
Whenever its status is read and when a session ends, the scheduler SHALL read the last 256 KiB of the log of each session it runs for the last `rate_limit_event` line whose `rate_limit_info.unifiedWindows` has a `five_hour` or a `seven_day` window holding a `utilization` and a `resetsAt`. `claude_usage` SHALL be `{as_of, five_hour, seven_day}`: `as_of` the line's `written_at` as RFC 3339 UTC with `Z` (null when the line has none); each window `{percent, resets_at, status}` with `percent` the utilization × 100 rounded, `resets_at` RFC 3339 UTC with `Z`, and `status` the window's `status` (`allowed`, `allowed_warning` or `rejected`; any other or missing value read as `allowed`), or null when the line has no such window.

#### Scenario: Usage said by an agent at work
- **WHEN** an agent at work printed `{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1796576400,"unifiedWindows":{"five_hour":{"utilization":0.26,"resetsAt":1796576400,"status":"allowed"},"seven_day":{"utilization":0.45,"resetsAt":1796850000,"status":"allowed"}}},"written_at":"2026-12-06T13:56:44.015Z"}`
- **THEN** its `claude_usage` is `{"as_of": "2026-12-06T13:56:44Z", "five_hour": {"percent": 26, "resets_at": "2026-12-06T17:00:00Z", "status": "allowed"}, "seven_day": {"percent": 45, "resets_at": "2026-12-09T21:00:00Z", "status": "allowed"}}`

#### Scenario: Latest line wins
- **WHEN** a session's log has a usage event at 42% followed by one at 43%
- **THEN** `claude_usage.five_hour.percent` is 43

#### Scenario: Window at its limit
- **WHEN** the last usage event's `five_hour` has `utilization` 1 and `status` `rejected`
- **THEN** `claude_usage.five_hour` is `{"percent": 100, …, "status": "rejected"}`

#### Scenario: Only the five-hour window
- **WHEN** the last usage event has `five_hour` and no `seven_day`, and no earlier reading was kept
- **THEN** `claude_usage.seven_day` is null

### Requirement: Watching pull requests
On each pass over the queue, after starting what it can, the scheduler SHALL watch the pull request (see `pull-request-review`) of every task of every project in `review` or `merging`, blocked or not, that no run holds and whose last watch by this server is at least its project's `[review] poll_secs` old, one task at a time, without taking a place among the runs and whatever the scheduler is paused for. A watch that moves a task SHALL publish `changed` for it (and `waits-on-human` when its next move becomes a human's), and one that moves it to `revise` SHALL ask for another pass so its agent starts. A watch that fails SHALL be recorded as the task's problem, as a failed run is, and tried again at the next due watch. `run <task>` on a task in `review` or `merging` SHALL watch it at once (see `cli`).

#### Scenario: Due watch
- **WHEN** a task in review was last watched 61 seconds ago with `poll_secs = 60`, and a pass runs
- **THEN** its pull request is read once in that pass

#### Scenario: Not due yet
- **WHEN** a task in review was watched 10 seconds ago with `poll_secs = 60`, and a pass runs
- **THEN** its pull request is not read in that pass

#### Scenario: Comment sends it to an agent
- **WHEN** a watch moves a task to revise
- **THEN** `changed` is published for it and a revise agent starts on the next pass, taking a place among the runs

#### Scenario: Watch fails
- **WHEN** `gh` fails while watching a task in review
- **THEN** the task's `problem` is the failure and the task is unchanged

#### Scenario: Paused scheduler still watches
- **WHEN** the scheduler is paused for every project and a task in review is due
- **THEN** its pull request is watched, and if that moves it to revise no agent starts until the scheduler resumes

### Requirement: Current log in task views
Every task view the server answers with (a task, a project's tasks, `GET /tasks`) SHALL carry `current_log`: the name of the log of the session the server's scheduler has at work on the task, as `running[].log` in the scheduler status names it; null when none is at work, also between two sessions of a run.

#### Scenario: Session at work
- **WHEN** the scheduler's agent works on `add-due-dates` and writes `20260101T000000Z-building.jsonl`
- **THEN** `GET …/tasks/add-due-dates` answers `"current_log": "20260101T000000Z-building.jsonl"`

#### Scenario: No session at work
- **WHEN** no agent works on `add-due-dates`
- **THEN** its view has `"current_log": null`

### Requirement: Claude usage kept and saved
The scheduler SHALL keep the last Claude usage read, also after its session ends and after a window's reset: a later reading SHALL replace `as_of` and each window it has, and keep a window it lacks. It SHALL save what it keeps in `FACTORY_HOME/claude-usage.json` whenever it changes, and a server that starts SHALL report what that file says until a log says more; a missing or unreadable file SHALL mean nothing is known (an unreadable one said on the error stream). A save that fails SHALL be said on the error stream and the usage still kept in memory.

#### Scenario: Kept after the session ends
- **WHEN** the session whose log said 64% ended and no agent is at work
- **THEN** `claude_usage.five_hour.percent` is still 64

#### Scenario: Kept past its reset
- **WHEN** the last reading's five-hour window resets at 2026-12-04T19:30:00Z and the status is read at 19:31
- **THEN** `claude_usage.five_hour` is still that window, with `resets_at` "2026-12-04T19:30:00Z"

#### Scenario: Window missing from a later reading
- **WHEN** a reading had both windows and a later one has only `five_hour`
- **THEN** `claude_usage` has the later `five_hour`, the earlier `seven_day` and the later `as_of`

#### Scenario: Restart
- **WHEN** the server read a usage of 64%, is stopped and started again, and no agent has run since
- **THEN** `claude_usage.five_hour.percent` is 64

#### Scenario: Log without a usage event
- **WHEN** the only session at work printed no `rate_limit_event` with a window, or its log cannot be read
- **THEN** `claude_usage` keeps what was last read, null if nothing was
