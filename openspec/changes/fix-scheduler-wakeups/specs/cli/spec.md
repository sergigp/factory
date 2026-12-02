## MODIFIED Requirements

### Requirement: Success output
On success a verb SHALL print its result on stdout and nothing on stderr (except `run --follow` progress, and the note of `run`/`scheduler resume` on a project that stays paused, see "Resuming one project while everything is paused"). Without `--json` it SHALL print the human-readable view; with `--json` the result as indented, multi-line JSON and a newline, with the fields the HTTP API returns for it (see `http-api`).

#### Scenario: JSON success
- **WHEN** the user runs `factory init --json` in an initialised repository
- **THEN** stdout is an indented JSON object with `created: false`, `base_branch` and `config_file`, and the exit status is 0

#### Scenario: Lists as arrays
- **WHEN** the user runs `factory list --json`, `factory list --all --json` or `factory projects --json`
- **THEN** stdout is a JSON array (of tasks, of projects with their tasks, of `{ "name", "repository" }`)

### Requirement: Run
`run <TASK>` SHALL ask the server to start the task's agent now and print the task once its run holds it. `run` without a task SHALL resume the scheduler as `scheduler resume` does (only the project named with `--project`, or every project without it) and print the scheduler view. Its help SHALL say that with `--project` only that project is resumed.

#### Scenario: Nothing to run
- **WHEN** the user runs `factory run t` on a task in ready-to-build
- **THEN** it fails with code `no-agent-works` and message `no agent works in ready-to-build: there is nothing to run`

#### Scenario: Resume
- **WHEN** the user runs `factory run` while the scheduler is paused for every project
- **THEN** the scheduler is resumed and its view is printed with `paused: false`

#### Scenario: Help names the project scope
- **WHEN** the user runs `factory run --help`
- **THEN** the help says that without a task it resumes the scheduler, for the project named with `--project` only when one is named

### Requirement: Scheduler verbs and --project
`scheduler pause|resume` SHALL act on every project, or with `--project` on that one only, and print the scheduler view. `scheduler status` with `--project` SHALL keep only that project's tasks in `running` and `queue`, and only that project in `paused_projects`, leaving `paused` and `max_agents` as they are. See `scheduler`.

#### Scenario: Pause one project
- **WHEN** the user runs `factory --project todo-cli scheduler pause --json`
- **THEN** the printed view lists `todo-cli` in `paused_projects`

#### Scenario: Unknown project
- **WHEN** the user runs `factory --project nope scheduler pause`
- **THEN** it fails with `project-not-found`

#### Scenario: Status of one project hides other projects' pauses
- **WHEN** the scheduler is paused for `api` by name and the user runs `factory --project todo-cli scheduler status --json`
- **THEN** `paused_projects` is empty

## ADDED Requirements

### Requirement: Resuming one project while everything is paused
When `run` without a task or `scheduler resume` is given `--project <p>` and the answer says every project is still paused, the CLI SHALL, without `--json`, print on stderr `note: every project is paused, so '<p>' still starts no agent; \`factory scheduler resume\` without --project resumes them all`, and still print the view on stdout and exit 0. With `--json` it SHALL print nothing on stderr.

#### Scenario: Run with a project while everything is paused
- **WHEN** the scheduler is paused for every project and the user runs `factory --project todo-cli run`
- **THEN** stdout shows the view with `scheduler:  paused`, stderr is the note naming `todo-cli`, and the exit status is 0

#### Scenario: JSON stays quiet
- **WHEN** the scheduler is paused for every project and the user runs `factory --project todo-cli scheduler resume --json`
- **THEN** stdout is the view with `paused: true` and stderr is empty

#### Scenario: Nothing to note
- **WHEN** only `todo-cli` is paused and the user runs `factory --project todo-cli run`
- **THEN** the view shows the scheduler running and stderr is empty
