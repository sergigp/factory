# task-usage Specification

## Purpose
What agents spent on each task, by phase: the cost of their sessions and their agent time, kept in the task's record so lists and stats need not read the agents' logs.

## Requirements

### Requirement: Usage in the task record
A task's `task.json` SHALL hold `usage`: for each of `planning`, `building`, `verification`, `publishing` and `review`, `{cost_micros, seconds}`, the summed cost in micro-dollars and the summed run time in whole seconds of the agent sessions of that phase. A new task SHALL start with every phase at zero. A task's **cost** is the sum over its phases, and its **agent time** the sum of their seconds.

#### Scenario: New task
- **WHEN** the user runs `factory add "Add due dates"`
- **THEN** its `task.json` has `usage` with each of the five phases at `{"cost_micros": 0, "seconds": 0}`

### Requirement: Usage recorded when a session ends
When a phase agent's session ends, its phase SHALL gain the session's cost, from the last `result` line of its log as the timeline reads it (none = 0), and its run time, as the factory log's `session-ended` entry says it. A revise session SHALL count as `review`. The title agent SHALL count nothing.

#### Scenario: Planning session with a result
- **WHEN** a planning session ran 300 seconds and its log ends with a `result` line of `total_cost_usd` 1.04
- **THEN** the task's `usage.planning` grows by `{"cost_micros": 1040000, "seconds": 300}`

#### Scenario: Revise session
- **WHEN** a revise session of 120 seconds costing $0.50 ends
- **THEN** `usage.review` grows by `{"cost_micros": 500000, "seconds": 120}`

#### Scenario: Session without a result
- **WHEN** a building session was cut after 60 seconds and its log has no `result` line
- **THEN** `usage.building.seconds` grows by 60 and its cost does not change

### Requirement: Usage of tasks stored before it
When the server starts, before any agent runs, every task whose record has no `usage` SHALL get it, once, from its logs: each agent session log in `logs/agents/` adds its cost to the phase its name says, and each `session-ended` entry of `logs/factory.jsonl` adds its seconds to its phase (revise counted as review). A session with no `result` line adds no cost; one with no `session-ended` entry adds no time. A record that has `usage` SHALL be left as it is.

#### Scenario: Task stored before usage
- **WHEN** a task stored without `usage` has two planning logs ending with `result` lines of $1.50 and $2.73, and `session-ended` entries of 300 and 420 seconds in planning
- **THEN** after the server starts its `usage.planning` is `{"cost_micros": 4230000, "seconds": 720}` and every other phase is zero

#### Scenario: Started again
- **WHEN** the server starts a second time
- **THEN** no task's `usage` changes

### Requirement: Backfill failures
A project whose tasks' usage cannot be backfilled SHALL be said on the server's error stream, "factory server: could not backfill the usage of <project>: <message>", and the server SHALL start anyway.

#### Scenario: Unreadable record
- **WHEN** a task record of `todo-cli` cannot be read when the server starts
- **THEN** the error stream says "factory server: could not backfill the usage of todo-cli: …" and the server serves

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
