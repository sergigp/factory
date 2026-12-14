## ADDED Requirements

### Requirement: Auto build on add
`factory add` SHALL take `--auto-build`, which creates the task with auto build on (see `task-lifecycle`, "Auto build flag"); without it the task is created with auto build off. Its output SHALL be the same as any add's.

#### Scenario: Add with auto build
- **WHEN** the user runs `factory add "Add due dates" --auto-build` and it becomes task 4
- **THEN** stdout is `#4 added · backlog · needs you · <1m`, and `factory status 4 --json` has `auto_build` true

#### Scenario: Help names the flag
- **WHEN** the user runs `factory add --help`
- **THEN** the help lists `--auto-build` and says the plan goes to building without waiting for approval

### Requirement: Auto build in the short status
Without flags, `status` of a task with auto build on, while it is in `backlog` or `planning`, SHALL print the line `auto build: builds once the plan is ready, without approval` right after its `<phase> · <waiting label>` line. In any other phase, or with auto build off, there SHALL be no such line.

#### Scenario: Planning an auto-build task
- **WHEN** task 4 "Add due dates" with auto build on is in planning
- **THEN** `factory status 4` prints `#4 Add due dates`, `planning · <waiting label>`, then `auto build: builds once the plan is ready, without approval`

#### Scenario: Building an auto-build task
- **WHEN** that task is in building
- **THEN** `factory status 4` prints no `auto build:` line
