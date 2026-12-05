## ADDED Requirements

### Requirement: Build progress on cards
A card of a task in building whose `plan_progress` is set SHALL show, under its status line, "<done> of <total> tasks done" and a progress bar named "Build progress" whose value is `done` out of `total`. A card whose `plan_progress` is null or missing (a factory server older than the field) SHALL show neither.

#### Scenario: Building with progress
- **WHEN** an agent builds a task whose `plan_progress` is `{ "done": 2, "total": 5 }`
- **THEN** its card shows "2 of 5 tasks done" and a "Build progress" bar at 2 of 5

#### Scenario: No progress known
- **WHEN** a building task's `plan_progress` is null
- **THEN** its card shows no task count and no progress bar

### Requirement: Board follows a build
While any task of the board is in building with an agent running, the app SHALL read the board again every 5 seconds, on top of reading it whenever the factory changes, so build progress moves without the factory sending an event. When no agent builds, it SHALL stop reading on a timer.

#### Scenario: Agent ticks a task
- **WHEN** an agent building a task ticks one more checkbox in its `tasks.md`
- **THEN** within about 5 seconds its card's count and bar show one more task done, without a reload

#### Scenario: Nothing building
- **WHEN** no agent builds any task
- **THEN** the board is read only when the factory changes
