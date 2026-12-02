## MODIFIED Requirements

### Requirement: Initialisation
`init` SHALL set up the repository containing the caller's directory, or the one at
`--repository <path>` (absolute, on the factory's machine), ignoring `--project`. With no
`<project home>/config.toml` it SHALL write one; with one it SHALL write nothing. It SHALL
never write inside the repository, and SHALL NOT read any file of the repository to decide.
The reply SHALL carry `created`, `base_branch` (of the project home's configuration) and
`config_file` (the project home's `config.toml` path).

#### Scenario: First init
- **WHEN** `factory init` runs in a repository with no configuration
- **THEN** `config.toml` is created in the project's home
- **AND** the reply is `created: true`, `base_branch: "main"`
- **AND** the text output is "initialised with base branch 'main'; declare the build, test and lint commands in <config_file>"

#### Scenario: Already initialised
- **WHEN** `factory init` runs where the project home already has a `config.toml`
- **THEN** nothing is written
- **AND** the reply is `created: false` with that configuration's base branch, shown as "already initialised with base branch '<branch>'"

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
`{name, repository}`. Other folders SHALL be skipped silently.

#### Scenario: List projects
- **WHEN** the home has `todo-cli` (repository `/code/todo-cli`) and `api` (repository `/code/work/api`)
- **THEN** `projects` returns `api` then `todo-cli` with their repositories, shown as an aligned name column then the repository

#### Scenario: Skip folders that are not projects
- **WHEN** the home also has `worktrees/` (no config), `broken/` (invalid TOML) and `anonymous/` (config without `repository`)
- **THEN** none of them is listed

#### Scenario: No projects
- **WHEN** the factory home does not exist or holds no project
- **THEN** the list is empty, shown as "no projects; run `factory init` inside a repository"

## ADDED Requirements

### Requirement: Single configuration file
The configuration in effect for a project SHALL be its project home's `config.toml` and
nothing else. A `.factory/config.toml` in the repository SHALL NOT be read.

#### Scenario: Committed file is not read
- **WHEN** the project home's config says `base_branch = "main"` and the repository has `.factory/config.toml` with `base_branch = "trunk"`
- **THEN** `factory config` shows base branch `main`

#### Scenario: Only a committed file
- **WHEN** the repository has `.factory/config.toml` and the project home has no `config.toml`
- **THEN** `factory config` fails with code `not-initialised`

## REMOVED Requirements

### Requirement: Committed configuration override
**Reason**: Left over from when the configuration lived in the repository. A project that had only this file was never listed, so it couldn't be named with `--project`, didn't appear on the board and wasn't scheduled. The factory now writes nothing to the repository and reads nothing from it.
**Migration**: Run `factory init` in the repository to create `<FACTORY_HOME>/<project>/config.toml`, then copy into it any settings from `.factory/config.toml` that should keep applying. The committed file can then be deleted.
