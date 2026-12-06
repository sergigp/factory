## MODIFIED Requirements

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 m" under a minute, "<n> m" under an hour and "<h> h <m> m" otherwise, minutes not padded, refreshed every 30 seconds. A time that is not known SHALL be left out of the text that would say it. A phase time is not known when `phase_clock` is null, missing from the task's JSON (a factory server older than the field) or its `since` is not a valid time; an agent's start is not known when `agent_started_at` is null, missing or not a valid time. The app SHALL never show "NaN".

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 5 m"

#### Scenario: Under a minute
- **WHEN** an agent started 20 seconds ago
- **THEN** its elapsed time reads "<1 m"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `agent_started_at` is null
- **THEN** its Agent running card on the task screen reads "Building agent running" with no time

#### Scenario: Server older than the phase clock
- **WHEN** an agent runs a building task and the factory's task JSON has neither `phase_clock` nor `agent_started_at`
- **THEN** its Running card shows no time and Sessions and logs starts with "An agent is at work."

#### Scenario: Not a valid time
- **WHEN** an agent runs a building task whose `phase_clock.since` and `agent_started_at` are "not a time"
- **THEN** its Running card shows no time and the scheduler line of Sessions and logs reads "An agent is at work."
