# Spec Delta

## MODIFIED Requirements

### Requirement: Agent sessions and log dialog
Where shown, "Agent sessions" SHALL list the task's sessions latest first with their time ("HH:MM" today, "<day> <Mon>" before), phase and outcome when known, each with "Open log", and be hidden when there are none. A session's phase SHALL be read from its log name `<time>-<phase>.jsonl` or `<time>-<phase>-<n>.jsonl`. The log dialog, titled "Agent session" with the log name as subtitle, SHALL show "Loading…", then the log text as is, "The session wrote nothing." when empty, or the failure as a danger notice.

#### Scenario: Missing log
- **WHEN** the factory has no such log
- **THEN** the dialog shows the factory's message as a danger notice

#### Scenario: Second session in the same second
- **WHEN** a task's logs are `20260101T000000Z-building.jsonl` and `20260101T000000Z-building-2.jsonl`
- **THEN** both sessions show the phase "Building", the `-2` one listed first
