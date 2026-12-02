## MODIFIED Requirements

### Requirement: Success output
On success a verb SHALL print its result on stdout and nothing on stderr (except `run --follow` progress, and the note of `run`/`scheduler resume` on a project that stays paused, see "Resuming one project while everything is paused"). Without `--json` it SHALL print the human-readable view; with `--json` the result as indented, multi-line JSON and a newline, with the fields the HTTP API returns for it (see `http-api`).

#### Scenario: JSON success
- **WHEN** the user runs `factory init --json` in an initialised repository
- **THEN** stdout is an indented JSON object with `created: false`, `base_branch` and `config_file`, and the exit status is 0

#### Scenario: Lists as arrays
- **WHEN** the user runs `factory list --json`, `factory list --all --json` or `factory projects --json`
- **THEN** stdout is a JSON array (of tasks, of projects with their tasks, of `{ "name", "repository", "readiness" }`)

### Requirement: Task view text
The human view of a task (`status`, `add`, `plan`, `build`, `feedback`, `report`, `answer`, `close`, `cancel`, `run`) SHALL be a line `<slug>  [<phase>]` followed by indented lines with labels padded to 14 characters, each only when it has a value, ending with `waits on:` and one `next:` line per legal command.

#### Scenario: New task
- **WHEN** the user runs `factory add "Add due dates to todos"`
- **THEN** stdout is `add-due-dates-todos  [backlog]`, `  description:  Add due dates to todos`, `  waits on:     human`, `  next:         factory plan add-due-dates-todos`

#### Scenario: Optional lines in order
- **WHEN** a task has values for them
- **THEN** after `description:` come `note:`, `comment:`, `blocked:`, `reported:`, `failed gates: <n> (a human is needed at <cap+1>)`, `failed on:`, `pull request:`, `worktree:`, `branch:`, `task files:`, `plan:`, `playbook:` (or `playbook:     none, the phase cannot run: <problem>`), `waits on:`, `agent:        running`, `problem:`, then the `next:` lines
