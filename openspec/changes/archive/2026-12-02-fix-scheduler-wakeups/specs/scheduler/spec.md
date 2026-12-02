## MODIFIED Requirements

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

### Requirement: Run refusals
A run request SHALL be refused, starting nothing and leaving the task unchanged, when the task cannot be driven by an agent now, is already being driven, its agent cannot be started, or the server is stopping.

#### Scenario: Refusal codes
- **WHEN** a client runs a task that is invalid, unknown, blocked, in a phase no agent works in, already running, not startable, or the server is stopping
- **THEN** the request fails respectively with `invalid-input` (bad slug), `project-not-found` or `not-found`, `blocked` "task is blocked: <reason>", `no-agent-works` "no agent works in <phase>: there is nothing to run", `already-running` "an agent is already running task '<slug>'", `not-ready-to-run` "cannot run '<slug>': <why>", or `server-stopping` "the factory server is stopping: it starts no agent"

#### Scenario: Run a task already running
- **WHEN** a client runs a task whose agent is at work, here or in another process
- **THEN** the request fails with `already-running` and the running agent is unaffected

#### Scenario: Run a task whose agent command is missing
- **WHEN** a client runs a task and the agent's command cannot be found
- **THEN** the request fails with `not-ready-to-run` "cannot run 'add-due-dates': the agent's command `claude` was not found"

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
