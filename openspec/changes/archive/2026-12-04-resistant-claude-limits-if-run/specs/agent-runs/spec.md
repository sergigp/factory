## ADDED Requirements

### Requirement: Usage limit recognised
A session whose process ended by itself SHALL count as having hit the usage limit when the last `"type": "result"` line of its log has `"api_error": "usage_limit_reached"`, whatever its exit status. Its reset time SHALL be the `resetsAt` (Unix seconds) of the log's last `rate_limit_info` with `status` `rejected`, in a `rate_limit_event` line or in `api_error_params`, else unknown.

#### Scenario: Limit with a reset time
- **WHEN** an agent prints a `rate_limit_event` with `rate_limit_info` `{"status": "rejected", "resetsAt": 1796412600}`, then a `result` line with `"is_error": true` and `"api_error": "usage_limit_reached"`, and exits with status 1
- **THEN** the session ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z"

#### Scenario: Limit without a reset time
- **WHEN** an agent prints a line that is not JSON, then only a `result` line with `"api_error": "usage_limit_reached"`, and exits with status 1
- **THEN** the session ended "the agent hit the Claude usage limit"

#### Scenario: Another error
- **WHEN** an agent prints a `result` line with `"is_error": true` and `"api_error": "overloaded_error"` and exits with status 1
- **THEN** the session ended "the agent exited with status 1"

#### Scenario: Allowed rate limit event
- **WHEN** an agent prints a `rate_limit_event` with `status` `allowed`, then a successful `result` line, and exits with status 0
- **THEN** the session ended "the agent ended"

### Requirement: A run ends at the usage limit
A run SHALL end after a phase whose session hit the usage limit, starting no further agent, whatever the task's next move is.

#### Scenario: Limit after reporting done
- **WHEN** a building agent reports `done`, the gate passes, and its session then ends having hit the usage limit
- **THEN** the task advances to `verification` and the run ends with no verification agent started

## MODIFIED Requirements

### Requirement: Agent session end
The system SHALL describe how a session ended as "the agent ended" (status 0), "the agent exited with status <n>", "the agent was killed" (ended by a signal), "the agent ran out of time and was stopped", or, for a session that hit the usage limit (see "Usage limit recognised"), "the agent hit the Claude usage limit, which resets at <reset time as RFC 3339 UTC, to the second, with `Z`>" or "the agent hit the Claude usage limit" when its reset time is unknown. A session still running after `[agent] timeout_minutes` SHALL have its whole process group killed with SIGKILL and count as timed out.

#### Scenario: Timeout
- **WHEN** an agent runs past its timeout
- **THEN** it and every process of its group are killed and the session is timed out

#### Scenario: Error exit
- **WHEN** the agent exits with status 3
- **THEN** the session ended "the agent exited with status 3" and its stderr is in its log

### Requirement: Acting on what the agent left
The system SHALL record `agent started` in the task's history before each agent starts.
After the session it SHALL leave the task as is when it left the phase, is blocked, or
gained history entries; act on a reported outcome as `advance` does (see `phase-gates`);
leave the task unchanged, counting no round, when the session hit the usage limit;
otherwise record `agent stalled`, which counts as a round (see `phase-gates`).

#### Scenario: Agent ends without reporting
- **WHEN** a publishing agent times out without reporting
- **THEN** the task records `agent stalled` with "the agent ran out of time and was stopped without reporting an outcome; its log is <log path>"

#### Scenario: Leftover report
- **WHEN** a task in `publishing` has a reported `done` outcome nobody acted on and is run
- **THEN** it advances to `published` with no agent started, and that phase run has no session end and no log

#### Scenario: Agent hits the usage limit without reporting
- **WHEN** a planning agent of a task with `failed_gates` 2 and round cap 2 ends having hit the usage limit without reporting
- **THEN** the task keeps `failed_gates` 2, is not blocked, has no `agent stalled` entry, and still waits on an agent
