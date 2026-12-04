## MODIFIED Requirements

### Requirement: Task and project verbs
The binary SHALL be named `factory` and SHALL accept these verbs: `init [--repository <PATH>]`, `projects`, `config`, `add <DESCRIPTION> [--slug <SLUG>]`, `edit <TASK> <DESCRIPTION>`, `list [--waiting] [--all]`, `status|instructions|history|log|plan|build|gate|advance|close|remove <TASK>`, `feedback <TASK> <TEXT>`, `report <TASK> <OUTCOME> [--reason <REASON>]`, `cancel <TASK> [--force]`, `answer <TASK> [ANSWERS]...`, `run [TASK] [--follow]` and `scheduler status|pause|resume`.

#### Scenario: Help and version
- **WHEN** the user runs `factory --help`, `factory <verb> --help` or `factory --version`
- **THEN** the help or `factory <version>` (e.g. `factory 0.1.0`) is printed and the exit status is 0

#### Scenario: Outcome validated by the server
- **WHEN** the user runs `factory report t finished`
- **THEN** the outcome `finished` is sent as typed and the server's refusal is reported (outcomes are `done`, `plan-gap`, `needs-human`; see `phase-gates`)

#### Scenario: Follow needs a task
- **WHEN** the user runs `factory run --follow`
- **THEN** it fails as a usage error because `<TASK>` is required

#### Scenario: Log of a task
- **WHEN** the user runs `factory log add-due-dates`
- **THEN** the task's timeline is printed in its text form (see `task-timeline`), or as its JSON view with `--json`

#### Scenario: Edit needs a description
- **WHEN** the user runs `factory edit add-due-dates`
- **THEN** it fails as a usage error because `<DESCRIPTION>` is required

#### Scenario: Edit prints the task
- **WHEN** the user runs `factory edit add-due-dates "Add due dates and an overdue filter"` on a backlog task
- **THEN** the task view is printed with the new description, or as JSON with `--json` (see `task-lifecycle`)
