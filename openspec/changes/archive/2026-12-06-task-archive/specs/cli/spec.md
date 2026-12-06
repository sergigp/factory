## ADDED Requirements

### Requirement: List archived flags
`factory list` SHALL take `--archived`, with `--offset <N>` and `--limit <N>` for paging, and answer the archived list (see `task-lifecycle`). `--archived` combined with `--waiting` or `--all`, or `--offset` / `--limit` without `--archived`, SHALL be a usage error.

#### Scenario: Archived with all
- **WHEN** the user runs `factory list --archived --all`
- **THEN** it fails as a usage error

#### Scenario: Next page
- **WHEN** the user runs `factory list --archived --offset 50`
- **THEN** the archived list is asked for with `offset` 50 and the default `limit`

### Requirement: Archived list text
`list --archived` SHALL print one line per task: the UTC date of `closed_at` (`YYYY-MM-DD`), two spaces, the outcome padded to 9, a space, `PR #<n>` (or `-` without a pull request) padded to 8, a space, the slug, then two spaces and the title when it has one. With `more`, a last line SHALL say `more: factory list --archived --offset <next offset>`. With no task it SHALL print `no archived tasks`.

#### Scenario: Two archived tasks
- **WHEN** `pin-todos` "Pin todos" merged on 2026-12-01 with pull request 41, and `remote-sync` without a title was cancelled on 2026-11-28
- **THEN** `factory list --archived` prints `2026-12-01  merged    PR #41   pin-todos  Pin todos` then `2026-11-28  cancelled -        remote-sync`

#### Scenario: More to read
- **WHEN** 60 tasks are archived and the user runs `factory list --archived`
- **THEN** 50 lines are printed, then `more: factory list --archived --offset 50`

#### Scenario: Empty archive
- **WHEN** no task is archived
- **THEN** `factory list --archived` prints `no archived tasks`

## MODIFIED Requirements

### Requirement: Task and project verbs
The binary SHALL be named `factory` and SHALL accept these verbs: `init [--repository <PATH>]`, `projects`, `config`, `add <DESCRIPTION> [--slug <SLUG>] [--image <PATH>]...`, `edit <TASK> <DESCRIPTION>`, `list [--waiting] [--all] [--archived [--offset <N>] [--limit <N>]]`, `status|instructions|history|log|plan|build|gate|advance|close|remove|approve|comments <TASK>`, `feedback <TASK> <TEXT> [--image <PATH>]...`, `report <TASK> <OUTCOME> [--reason <REASON>] [--complexity <LEVEL> --complexity-reason <TEXT> [--deploy-steps] [--manual-rollback]]`, `route <TASK> <ROUTE> [--reason <REASON>]`, `cancel <TASK> [--force]`, `answer <TASK> [ANSWERS]... [--image <PATH>]...`, `run [TASK] [--follow]` and `scheduler status|pause|resume`.

#### Scenario: Help and version
- **WHEN** the user runs `factory --help`, `factory <verb> --help` or `factory --version`
- **THEN** the help or `factory <version>` (e.g. `factory 0.1.0`) is printed and the exit status is 0

#### Scenario: Outcome validated by the server
- **WHEN** the user runs `factory report t finished`
- **THEN** the outcome `finished` is sent as typed and the server's refusal is reported (outcomes are `done`, `plan-gap`, `needs-human`; see `phase-gates`)

#### Scenario: Complexity validated by the server
- **WHEN** the user runs `factory report t done --complexity huge --complexity-reason "x"`
- **THEN** `huge` is sent as typed and the server's `invalid-input` refusal is reported

#### Scenario: Route validated by the server
- **WHEN** the user runs `factory route t sometimes`
- **THEN** it fails with code `invalid-input` and message `unknown route 'sometimes'; expected one of: auto, human`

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

