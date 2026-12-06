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

## REMOVED Requirements

### Requirement: Claude usage kept until it resets
**Reason**: Replaced by "Claude usage kept and saved": the board shows each window until a new reading, marking a window past its reset itself.
**Migration**: Clients read `claude_usage.five_hour` / `seven_day` and compare each `resets_at` with now.

## ADDED Requirements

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
