## ADDED Requirements

### Requirement: Cost in the task view
Every reply that shows a task (`factory status --json`, `factory list --json`, the board's task list) SHALL carry `cost_usd`: the task's cost (the sum of its usage's phases) in dollars, and null while its record has no `usage` (stored before it and not backfilled yet). The task view's text SHALL NOT change.

#### Scenario: Cost of a task
- **WHEN** a task's `usage` holds `planning` `{"cost_micros": 1040000}` and `building` `{"cost_micros": 8360000}`, and a client reads the board
- **THEN** the task's `cost_usd` is 9.4

#### Scenario: New task
- **WHEN** the user runs `factory add "Add due dates"` and reads it with `factory status add-due-dates --json`
- **THEN** its `cost_usd` is 0

#### Scenario: Record without usage
- **WHEN** a task's record has no `usage`
- **THEN** its `cost_usd` is null
