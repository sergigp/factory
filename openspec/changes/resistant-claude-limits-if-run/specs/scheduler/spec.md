## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: Pauses persist across restarts
The scheduler SHALL save its pauses and its usage limit wait to `scheduler.json` in the factory's home before they take effect, written whole and atomically, and a starting server SHALL restore them; no file SHALL mean nothing is paused and nothing waited for, and a file without `usage_limit_resets_at` (as written by earlier versions) SHALL mean no wait. A file that cannot be read or parsed SHALL make the server fail to start with "could not read <path>". A pause that cannot be saved SHALL fail the request and not take effect.

#### Scenario: Restart while paused
- **WHEN** the scheduler is paused for `api` and for everything, and the server is restarted
- **THEN** the restarted scheduler reports `paused: true` and `paused_projects: ["api"]` and starts no agent

#### Scenario: Saved file contents
- **WHEN** the scheduler is paused for everything and for `api`
- **THEN** `scheduler.json` contains pretty-printed JSON `{"paused": true, "paused_projects": ["api"]}` (two-space indent, names sorted) followed by a newline

#### Scenario: Restart while waiting for the usage limit
- **WHEN** the scheduler waits for the usage limit until 2026-12-04T19:30:00Z and the server is restarted before then
- **THEN** `scheduler.json` has `"usage_limit_resets_at": "2026-12-04T19:30:00Z"`, and the restarted scheduler reports it and starts no agent from the queue

### Requirement: Scheduler status
The scheduler status SHALL be `{max_agents, paused, paused_projects, usage_limit_resets_at, running, queue}`: `paused` for every project; `paused_projects` sorted; `usage_limit_resets_at` the end of the usage limit wait as RFC 3339 UTC with `Z` while it lasts, else null; `running` the tasks it drives as `{project, task, log}`; `queue` the tasks waiting on an agent that it does not drive, in queue order, as `{project, task, waiting_since, paused, problem}`. A queued task of a project that is not ready SHALL show as `problem` the `project-not-ready` message, unless it has a problem of its own.

#### Scenario: Status while busy
- **WHEN** `b-oldest` and `c-older` run and `a-newest` waits, with `max_agents` 2
- **THEN** status is `max_agents: 2`, `paused: false`, `paused_projects: []`, `usage_limit_resets_at: null`, `running` lists both with `log` set to their session log's file name, and `queue` lists `a-newest` with `waiting_since` its `updated_at`, `paused: false` and `problem: null`

#### Scenario: Between two sessions
- **WHEN** a run is checking a gate between two phases
- **THEN** its `running` entry has `log: null`

#### Scenario: Queued in a project that is not ready
- **WHEN** a task of `yarrtube` waits on an agent and `yarrtube` declares no playbook for publishing
- **THEN** its queue entry has `problem` "project 'yarrtube' is not ready: no playbook declared for publishing; set `playbook` under [publishing] in the config"
