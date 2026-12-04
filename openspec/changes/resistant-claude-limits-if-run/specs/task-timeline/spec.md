## MODIFIED Requirements

### Requirement: Session ends in the factory log
When an agent's session ends, the system SHALL append `{"kind": "session-ended", "log", "ended", "seconds"}`: the session's log name, how it ended as `agent-runs` says it ("the agent ended", "the agent exited with status <n>", "the agent was killed", "the agent ran out of time and was stopped", "the agent hit the Claude usage limit[, which resets at <time>]") and how long it ran in whole seconds. It SHALL be appended before the run acts on what the agent left.

#### Scenario: Agent exits with an error
- **WHEN** a building agent logging to `20261202T115000Z-building.jsonl` exits with status 1 after 75 seconds
- **THEN** the factory log gains `session-ended` with phase `building`, log `20261202T115000Z-building.jsonl`, ended "the agent exited with status 1" and seconds 75

#### Scenario: Agent hits the usage limit
- **WHEN** a planning agent ends after 2 seconds having hit the usage limit, which resets at 2026-12-04T19:30:00Z
- **THEN** the factory log gains `session-ended` with phase `planning`, ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z" and seconds 2
