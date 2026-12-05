## ADDED Requirements

### Requirement: Build progress in the task view
Every reply that shows a task SHALL carry `plan_progress`. It SHALL be null unless the task is in building, has a worktree, its project declares where plans go, and the plan folder holds a `tasks.md` with at least one checkbox line; then it SHALL be `{ "done": <n>, "total": <n> }`. A checkbox line starts, after optional indentation, with `-` or `*`, a space and `[ ]` (open) or `[x]`/`[X]` (done). A `tasks.md` outside the worktree, through `..` or a link, SHALL be ignored.

#### Scenario: Building task with ticked tasks
- **WHEN** a task in building has a plan whose `tasks.md` holds 5 checkbox lines, 2 of them `- [x]`
- **THEN** its `plan_progress` in `factory list --json`, `factory status --json` and `GET /api/v1/tasks` is `{ "done": 2, "total": 5 }`

#### Scenario: Nested and starred checkboxes
- **WHEN** the `tasks.md` holds `- [x] a`, `  * [X] b`, `  - [ ] c` and a line `[x] d` with no bullet
- **THEN** `plan_progress` is `{ "done": 2, "total": 3 }`

#### Scenario: Task list without checkboxes
- **WHEN** a building task's `tasks.md` has no checkbox line
- **THEN** its `plan_progress` is null

#### Scenario: No tasks file
- **WHEN** a building task's plan folder has no `tasks.md`, or the task has no worktree
- **THEN** its `plan_progress` is null

#### Scenario: Not building
- **WHEN** a task in ready-to-build or verification has a `tasks.md` with checkboxes
- **THEN** its `plan_progress` is null
