## MODIFIED Requirements

### Requirement: Task and project verbs
The binary SHALL be named `factory` and SHALL accept these verbs: `init [--repository <PATH>]`, `projects`, `config`, `add <DESCRIPTION> [--slug <SLUG>] [--image <PATH>]...`, `edit <TASK> <DESCRIPTION>`, `list [--waiting] [--all]`, `status|instructions|history|log|plan|build|gate|advance|close|remove|approve|comments <TASK>`, `feedback <TASK> <TEXT> [--image <PATH>]...`, `report <TASK> <OUTCOME> [--reason <REASON>] [--complexity <LEVEL> --complexity-reason <TEXT> [--deploy-steps] [--manual-rollback]]`, `route <TASK> <ROUTE> [--reason <REASON>]`, `cancel <TASK> [--force]`, `answer <TASK> [ANSWERS]... [--image <PATH>]...`, `run [TASK] [--follow]` and `scheduler status|pause|resume`.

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

### Requirement: Question and finding verbs
The command line SHALL accept `question add <TASK> --question <Q> [--context <C>] [--option <O>]... --recommendation <R>`, `question list <TASK> [--open]`, `finding add <TASK> --severity <S> --category <C> --location <L> --summary <S> --status <S> [--risk <R>] [--recommendation <R>]`, `finding fixed <TASK> <ID>...`, `finding list <TASK> [--markdown]` and `comment <TASK> <COMMENT_ID> <OUTCOME> --note <NOTE> [--reply <TEXT>] [--finding <ID>] [--question <ID>]`, sending every value as typed for the server to validate (see `questions`, `findings`, `pull-request-review`).

#### Scenario: Options in order
- **WHEN** an agent runs `factory question add t --question "Where?" --option "In the file" --option "In a table" --recommendation a`
- **THEN** the server receives the two options in that order, lettered `a` and `b`

#### Scenario: Finding fixed without ids
- **WHEN** the user runs `factory finding fixed add-due-dates`
- **THEN** it fails as a usage error

#### Scenario: Comment needs a note
- **WHEN** the user runs `factory comment add-due-dates r12 done`
- **THEN** it fails as a usage error because `--note` is required

#### Scenario: Comment prints the comment
- **WHEN** an agent records `done` for `r12` with note `renamed`
- **THEN** it prints `r12  done: renamed`, or the comment as JSON with `--json`

### Requirement: Run
`run <TASK>` SHALL ask the server to drive the task now and print the task once its run holds it: to start its agent, or, for a task in `review` or `merging`, to watch its pull request at once whatever `[review] poll_secs` says (see `pull-request-review`). `run` without a task SHALL resume the scheduler as `scheduler resume` does (only the project named with `--project`, or every project without it) and print the scheduler view. Its help SHALL say that with `--project` only that project is resumed.

#### Scenario: Nothing to run
- **WHEN** the user runs `factory run t` on a task in ready-to-build
- **THEN** it fails with code `no-agent-works` and message `no agent works in ready-to-build: there is nothing to run`

#### Scenario: Watch now
- **WHEN** the user runs `factory run t` on a task in review whose pull request was just merged on GitHub
- **THEN** the task is printed `closed`, with `merged outside` in its history

#### Scenario: Resume
- **WHEN** the user runs `factory run` while the scheduler is paused for every project
- **THEN** the scheduler is resumed and its view is printed with `paused: false`

#### Scenario: Help names the project scope
- **WHEN** the user runs `factory run --help`
- **THEN** the help says that without a task it resumes the scheduler, for the project named with `--project` only when one is named

### Requirement: Run and follow
`run <TASK> --follow` SHALL subscribe to the task's events before starting it, print `<task>: <event kind>` on stderr per event, and return the task view on stdout once the task waits on a human or on nobody, or waits on an agent that no agent runs. A task waiting on its pull request SHALL be followed on, through review, revise and merging, until the factory merges or closes it. If the event stream ends first it SHALL fail with code `internal`.

#### Scenario: Follow until a human is needed
- **WHEN** the user runs `factory run add-due-dates --follow` and the agent asks a question
- **THEN** stderr starts with `add-due-dates: changed` and stdout shows the task waiting on `human`, blocked

#### Scenario: Follow to the merge
- **WHEN** the user runs `factory run add-due-dates --follow` on a task in building whose route will be `auto`, and every agent reports done
- **THEN** stdout shows the task `closed` once the factory merged its pull request

#### Scenario: Refused start
- **WHEN** the task does not exist
- **THEN** it fails with `not-found` and nothing is printed on stderr before the error

## ADDED Requirements

### Requirement: Route and approve text
`route` and `approve` SHALL print the task view (see "Task view text"), or its JSON with `--json`. `comments` SHALL print the comments as `pull-request-review` says.

#### Scenario: Route printed
- **WHEN** the user runs `factory route add-due-dates human`
- **THEN** the task view is printed with the line `route: human (forced by a person)`
