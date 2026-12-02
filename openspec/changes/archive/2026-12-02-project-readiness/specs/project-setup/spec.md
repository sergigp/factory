# Spec Delta

## MODIFIED Requirements

### Requirement: Initialisation
`init` SHALL set up the repository containing the caller's directory, or the one at
`--repository <path>` (absolute, on the factory's machine), ignoring `--project`. With no
`<project home>/config.toml` it SHALL write one; with one it SHALL write nothing. It SHALL
never write inside the repository, and SHALL NOT read any file of the repository to decide.
The reply SHALL carry `created`, `base_branch` (of the project home's configuration),
`config_file` (the project home's `config.toml` path) and `readiness` (`{ready, missing}`,
see `project-readiness`) as the project stands once `init` is done.

#### Scenario: First init
- **WHEN** `factory init` runs in a repository with no configuration
- **THEN** `config.toml` is created in the project's home
- **AND** the reply is `created: true`, `base_branch: "main"`, and `readiness` with `ready: false` and the 4 undeclared playbooks among `missing`
- **AND** the text output is "initialised with base branch 'main'; declare the build, test and lint commands in <config_file>", then "not ready to run tasks yet:" and one line "  - <item>" per missing item

#### Scenario: Already initialised
- **WHEN** `factory init` runs where the project home already has a `config.toml`
- **THEN** nothing is written
- **AND** the reply is `created: false` with that configuration's base branch, shown as "already initialised with base branch '<branch>'"
- **AND** the readiness lines follow only when the project is not ready

#### Scenario: Init with a file committed in the repository
- **WHEN** `factory init` runs in a repository that has `.factory/config.toml` (base branch `trunk`) and no project home config
- **THEN** `config.toml` is created in the project's home
- **AND** the reply is `created: true`, `base_branch: "main"`
- **AND** `factory projects` then lists the project with its repository

#### Scenario: Init with a project name
- **WHEN** `init` is sent with `--project api` from inside repository `todo-cli`
- **THEN** it sets up `todo-cli`

#### Scenario: Init outside a repository
- **WHEN** `init` runs from a directory that is not inside a git repository
- **THEN** it fails with code `not-in-repository`

### Requirement: Projects listing
`projects` SHALL list, ordered by name, every folder directly under the factory home
whose own `config.toml` parses and names a `repository`, as a JSON array of
`{name, repository, readiness}` (see `project-readiness`). Other folders SHALL be skipped
silently. In the text form, a project that is not ready SHALL be followed by "  not ready:"
and one line "    - <item>" per missing item.

#### Scenario: List projects
- **WHEN** the home has `todo-cli` (repository `/code/todo-cli`) and `api` (repository `/code/work/api`), both ready
- **THEN** `projects` returns `api` then `todo-cli` with their repositories and `readiness.ready: true`, shown as an aligned name column then the repository

#### Scenario: Project not ready
- **WHEN** `api` declares no playbook for publishing
- **THEN** its entry has `readiness: {"ready": false, "missing": ["no playbook declared for publishing; set `playbook` under [publishing] in the config"]}`, and the text form lists that item under it

#### Scenario: Skip folders that are not projects
- **WHEN** the home also has `worktrees/` (no config), `broken/` (invalid TOML) and `anonymous/` (config without `repository`)
- **THEN** none of them is listed

#### Scenario: No projects
- **WHEN** the factory home does not exist or holds no project
- **THEN** the list is empty, shown as "no projects; run `factory init` inside a repository"
