## ADDED Requirements

### Requirement: Session usage
Each `session` entry SHALL have `usage`: what the session used, from the last line of its log that is a JSON object with `type` `result`, as `{cost_usd, output_tokens, cache_write_tokens}` from its `total_cost_usd`, `usage.output_tokens` and `usage.cache_creation_input_tokens`. `usage` SHALL be null when the log has no such line in its last 256 KiB, or that line lacks one of the fields. The timeline's text form SHALL NOT show it.

#### Scenario: Session that ended with a result
- **WHEN** a building session's log ends with `{"type":"result","total_cost_usd":1.04,"usage":{"output_tokens":9982,"cache_creation_input_tokens":59690,"cache_read_input_tokens":1832900}}`
- **THEN** its `session` entry has `usage` `{"cost_usd": 1.04, "output_tokens": 9982, "cache_write_tokens": 59690}`

#### Scenario: Session at work
- **WHEN** a building agent started at 11:50 and its log has no `result` line yet
- **THEN** its `session` entry has `usage` null

#### Scenario: Result line cut short
- **WHEN** a session's log ends with `{"type":"result","total_cost_usd":1.` and no other `result` line
- **THEN** its `session` entry has `usage` null

#### Scenario: Text form unchanged
- **WHEN** a session with usage is printed by `factory log <task>` as text
- **THEN** its line is the same as without usage
