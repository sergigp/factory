## MODIFIED Requirements

### Requirement: Timeline query
`factory log <task>` (`timeline`) SHALL return `{slug, entries}`: the task's history entries and its factory log merged, oldest first, by `at`, a factory log entry first on a tie (it is written before the move it explains). It SHALL fail with `not-found` for a missing task. Each entry SHALL have `at`, `phase` and `kind`: `history` (`event`, `from`, `to`, `note`, `details`: the entry's details, see `task-lifecycle` "History details", null when it has none), `session`, `gate` (`passed`, `checks`) or `run-failed` (`message`).

#### Scenario: Merged by time
- **WHEN** a task was started at 11:49, its run failed at 11:50, and its building gate failed at 12:04
- **THEN** the timeline is the `history` entry `started`, the `run-failed` entry, then the `gate` entry, with the `history` entry `gate failed` after the `gate` entry

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** the timeline fails with code `not-found` and "task 'ghost' not found"

#### Scenario: Details in the timeline
- **WHEN** a task's building agent exited with status 1 without reporting an outcome
- **THEN** its timeline has the `history` entry `agent stalled` with `details` `{"kind": "agent-stalled", "exit": "failed"}`, and its `started` entry has `details` null
