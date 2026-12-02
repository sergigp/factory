## MODIFIED Requirements

### Requirement: Factory home
The system SHALL keep every file it owns under the factory home: the directory in
`FACTORY_HOME`, or `$HOME/.factory` when it is unset. Each project SHALL live in
`<factory home>/<project>/`, `<project>` being the directory name of the repository's
main checkout. Playbooks SHALL live in `<factory home>/playbooks/`, shared by every
project.

#### Scenario: Default home
- **WHEN** `FACTORY_HOME` is unset and the repository's main checkout is `/code/todo-cli`
- **THEN** the project's home is `$HOME/.factory/todo-cli`

#### Scenario: Overridden home
- **WHEN** `FACTORY_HOME=/tmp/f` is set
- **THEN** every project's files, and the playbooks, live under `/tmp/f`

#### Scenario: Project layout
- **WHEN** a project `todo-cli` has a task `add-due-dates`
- **THEN** its config is `<home>/todo-cli/config.toml`
- **AND** the task's record is `<home>/todo-cli/tasks/add-due-dates/task.json`
- **AND** the task's agent session logs are in `<home>/todo-cli/tasks/add-due-dates/logs/agents/`
- **AND** the task's timeline log is `<home>/todo-cli/tasks/add-due-dates/logs/factory.jsonl`
- **AND** the task's worktree defaults to `<home>/todo-cli/worktrees/add-due-dates`

