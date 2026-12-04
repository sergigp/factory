# Spec Delta

## MODIFIED Requirements

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 min" under a minute, "<n> min" under an hour and "<h> h <mm> min" otherwise, minutes padded to two digits, refreshed every 30 seconds. An agent whose `agent_started_at` is not known SHALL be said without an elapsed time. `agent_started_at` is not known when it is null, missing from the task's JSON (a factory server older than the field), or not a valid time; the app SHALL never show "NaN".

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 05 min"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `agent_started_at` is null
- **THEN** its status reads "Agent is building"

#### Scenario: Server older than the start time
- **WHEN** an agent runs a planning task and the factory's task JSON has no `agent_started_at` field
- **THEN** its card reads "Agent is planning" and the Logs tab starts with "An agent is at work."

#### Scenario: Start not a valid time
- **WHEN** an agent runs a building task whose `agent_started_at` is "not a time"
- **THEN** its status reads "Agent is building"
