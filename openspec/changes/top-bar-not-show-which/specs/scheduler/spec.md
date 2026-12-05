## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Claude usage from the agents' logs
Whenever its status is read and when a session ends, the scheduler SHALL read the last 256 KiB of the log of each session it runs for the last `rate_limit_event` line whose `rate_limit_info.unifiedWindows.five_hour` has a `utilization` and a `resetsAt`. `claude_usage` SHALL be `{percent, resets_at}`: `percent` the utilization × 100 rounded, `resets_at` RFC 3339 UTC with `Z`.

#### Scenario: Usage said by an agent at work
- **WHEN** an agent at work printed `{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1796412600,"unifiedWindows":{"five_hour":{"utilization":0.64,"resetsAt":1796412600,"status":"allowed"}}}}` and the status is read before 2026-12-04T19:30:00Z
- **THEN** its `claude_usage` is `{"percent": 64, "resets_at": "2026-12-04T19:30:00Z"}`

#### Scenario: Latest line wins
- **WHEN** a session's log has a usage event at 42% followed by one at 43%
- **THEN** `claude_usage.percent` is 43

### Requirement: Claude usage kept until it resets
The scheduler SHALL keep the last Claude usage read, a later read replacing it, also after its session ends, and report `claude_usage` null once its `resets_at` is not in the future. Nothing SHALL be saved: a restarted server reports null until a session's log says the usage again.

#### Scenario: Kept after the session ends
- **WHEN** the session whose log said 64% ended and no agent is at work, before its reset time
- **THEN** `claude_usage` is still `{"percent": 64, …}`

#### Scenario: Reset time passed
- **WHEN** the last usage read resets at 2026-12-04T19:30:00Z and the status is read at 2026-12-04T19:30:00Z or later
- **THEN** `claude_usage` is null

#### Scenario: Log without a usage event
- **WHEN** the only session at work printed no `rate_limit_event` with `unifiedWindows.five_hour`, or its log cannot be read
- **THEN** `claude_usage` keeps what was last read, null if nothing was
