## ADDED Requirements

### Requirement: Agent line of the task view text
In the task view text, the `agent:` line SHALL read `running since <agent_started_at>` while an agent runs the task and its start is known, and `running` when it is not known.

#### Scenario: Agent at work
- **WHEN** an agent started on a task at 2026-12-03T18:02:00Z and still runs it
- **THEN** `factory status <task>` shows `  agent:        running since 2026-12-03T18:02:00+00:00`
