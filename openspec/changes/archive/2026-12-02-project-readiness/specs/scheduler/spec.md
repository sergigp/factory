# Spec Delta

## MODIFIED Requirements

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
When a run picked from the queue fails (preflight or error), the scheduler SHALL record the error message as the task's `problem`, keep the task queued with it, and go on with the other tasks. It SHALL NOT start that task from the queue again until the task changes, its project or everything is resumed, or it is run by name. No problem SHALL be recorded when the task was already running elsewhere, the server was stopping, or the run failed because its project is not ready: the project's readiness decides when the task is started again.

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
- **THEN** no problem is recorded for the task, and it is started by the first pass that finds the project ready

### Requirement: Scheduler status
The scheduler status SHALL be `{max_agents, paused, paused_projects, running, queue}`: `paused` for every project; `paused_projects` sorted; `running` the tasks it drives as `{project, task, log}`; `queue` the tasks waiting on an agent that it does not drive, in queue order, as `{project, task, waiting_since, paused, problem}`. A queued task of a project that is not ready SHALL show as `problem` the `project-not-ready` message, unless it has a problem of its own.

#### Scenario: Status while busy
- **WHEN** `b-oldest` and `c-older` run and `a-newest` waits, with `max_agents` 2
- **THEN** status is `max_agents: 2`, `paused: false`, `paused_projects: []`, `running` lists both with `log` set to their session log's file name, and `queue` lists `a-newest` with `waiting_since` its `updated_at`, `paused: false` and `problem: null`

#### Scenario: Between two sessions
- **WHEN** a run is checking a gate between two phases
- **THEN** its `running` entry has `log: null`

#### Scenario: Queued in a project that is not ready
- **WHEN** a task of `yarrtube` waits on an agent and `yarrtube` declares no playbook for publishing
- **THEN** its queue entry has `problem` "project 'yarrtube' is not ready: no playbook declared for publishing; set `playbook` under [publishing] in the config"
