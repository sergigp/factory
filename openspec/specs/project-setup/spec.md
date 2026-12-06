# project-setup Specification

## Purpose
How the factory locates its files (`FACTORY_HOME`), sets a repository up as a project
(`init`), reads a project's `config.toml` (keys and defaults), shows the
configuration in effect (`config`), lists projects (`projects`) and selects the project a
command or query acts on. Running agents is `agent-runs`; gates and checks are
`phase-gates`; worktree creation is `worktrees-and-pull-requests`.

## Requirements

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

### Requirement: Repository resolution
The system SHALL resolve the repository a directory belongs to as the main checkout of
the git repository containing it, whether the directory is the main checkout, a folder
inside it, or a folder inside any of its worktrees.

#### Scenario: From a subfolder
- **WHEN** a command is run from `<repo>/src/cli`
- **THEN** it acts on the project of `<repo>`

#### Scenario: From a worktree
- **WHEN** a command is run inside a linked worktree of `<repo>`
- **THEN** it acts on the project of `<repo>`, not of the worktree's directory

### Requirement: Project selection
Every command and query except `init`, `projects` and the all-projects listing SHALL act
on the project named with `--project <name>` when one is given, whatever the directory;
otherwise on the repository containing the caller's directory. A named project SHALL be
one of the listed projects (see "Projects listing"), opened from its recorded repository
path without consulting git.

#### Scenario: Named project from anywhere
- **WHEN** a query names project `todo-cli` from a directory outside any repository
- **THEN** it acts on `todo-cli`

#### Scenario: Unknown project
- **WHEN** a command names project `api` and no listed project has that name
- **THEN** it fails with code `project-not-found` and message "project 'api' not found; `factory projects` lists the projects the factory is set up for"

#### Scenario: Outside a repository with no project named
- **WHEN** a command or query names no project and the directory is not inside a git repository
- **THEN** it fails with code `not-in-repository` and message "not inside a git repository: <dir>; pass --project <name> (see `factory projects`) or cd into a repository"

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

### Requirement: Initial configuration file
The file `init` writes SHALL contain `repository` (the main checkout's absolute path),
`base_branch = "main"` and an `[agent]` table with every agent default written out. It
SHALL end with commented examples of the phase tables (`[planning]` through `[publishing]`
and `[revise]`) when no phase declares a playbook, of `[review]` and `[merging]` when
neither is declared, and of `[commands]` when no command is declared.

#### Scenario: Fresh file
- **WHEN** `init` creates the config of `/code/todo-cli`
- **THEN** it has `repository = "/code/todo-cli"`, `base_branch = "main"`, `[agent]` with `command = "claude"`, `timeout_minutes = 60` and the default `allowed_tools`
- **AND** commented `# [planning]` ... `# [publishing]`, `# [revise]`, `# [review]` with `auto_merge`, `human_paths`, `human_checks`, `bots`, `max_rounds` and `poll_secs`, `# [merging]` with `method`, and `# [commands]` examples follow

### Requirement: One repository per project home
The system SHALL refuse to act on a repository whose project home's `config.toml` names
a different `repository`. A home config without `repository` SHALL be accepted.

#### Scenario: Same directory name, different repository
- **WHEN** `<home>/todo-cli/config.toml` has `repository = "/code/other/todo-cli"` and a command runs in `/code/todo-cli`
- **THEN** it fails with "<home>/todo-cli belongs to the repository at /code/other/todo-cli, not to /code/todo-cli; set FACTORY_HOME to keep this repository's tasks elsewhere" and changes nothing

### Requirement: Configuration keys
The configuration SHALL be TOML with top-level `repository` (optional), `base_branch`
(required) and `worktrees_dir` (optional); optional tables `[planning]`, `[building]`,
`[verification]`, `[publishing]`, `[revise]` each with `playbook`, `checks` (gate name to
shell command) and an optional `agent` table (see "Per-phase agent settings"), plus `plan`
in `[planning]`; `[review]` with `auto_merge` (`never`,
`low`, `medium` or `high`, default `never`), `human_paths` (globs over the files a pull
request changes, `**` crossing folders, default none), `human_checks` (name to shell
command, default none), `bots` (GitHub logins read as bots, default none), `max_rounds`
(revise rounds before a person is needed, default 3) and `poll_secs` (seconds between two
watches of a pull request, default 60); `[merging]` with `method` (`squash`, `merge` or
`rebase`, default: the repository's own); `[commands]` with optional `build`, `test`,
`lint`; and `[agent]`. Unknown keys SHALL be ignored. Playbook names, commands and agent
setting values SHALL NOT be validated on read; `auto_merge` and `method` SHALL be, failing to read the config
with their allowed values named, and so SHALL every glob of `human_paths`, failing to read
the config with `invalid human_paths glob '<glob>': <why>`. A glob is never dropped.

#### Scenario: Minimal config
- **WHEN** a config contains only `base_branch = "main"`
- **THEN** no phase declares a playbook or checks, no command is declared, the agent defaults apply, `auto_merge` is `never`, `max_rounds` is 3, `poll_secs` is 60 and no merge method is set

#### Scenario: Unusable config
- **WHEN** the config in effect is not valid TOML or lacks `base_branch`
- **THEN** every command and query on the project fails, naming the file that could not be parsed

#### Scenario: Unknown auto_merge
- **WHEN** the config says `[review] auto_merge = "always"`
- **THEN** every command and query on the project fails, naming the file and the allowed values `never, low, medium, high`

#### Scenario: Invalid human_paths glob
- **WHEN** the config says `[review] human_paths = ["**.sql"]`
- **THEN** every command and query on the project fails, naming the file and `invalid human_paths glob '**.sql'`, and no watch decides a route with that config

#### Scenario: Plan path and task placeholder
- **WHEN** `[planning] plan = "openspec/changes/{task}"` and the task is `add-due-dates`
- **THEN** the task's plan is `openspec/changes/add-due-dates` inside its worktree
- **AND** `{task}` in a check command is likewise replaced by the slug

#### Scenario: Invalid agent values still load
- **WHEN** `[building.agent]` has `timeout_minutes = 0` and `mcp_servers = ["nope"]`
- **THEN** `factory config` shows the configuration, and the project is not ready (see `project-readiness`)

### Requirement: Worktrees directory
`worktrees_dir` SHALL be taken as absolute, as `$HOME` when it is `~`, as under `$HOME`
when it starts with `~/`, or else as relative to the repository root. A value starting
with `~` followed by anything other than `/` SHALL be refused. Without it, worktrees
SHALL go in `<project home>/worktrees`.

#### Scenario: Configured worktrees directory
- **WHEN** `worktrees_dir` is `/tmp/trees`, `~/.herdr/worktrees/todo-cli`, or `.trees`
- **THEN** task `add-due-dates`'s worktree is `/tmp/trees/add-due-dates`, `$HOME/.herdr/worktrees/todo-cli/add-due-dates`, or `<repo>/.trees/add-due-dates` respectively

#### Scenario: Home directory
- **WHEN** `worktrees_dir` is `~`
- **THEN** task `add-due-dates`'s worktree is `$HOME/add-due-dates`

#### Scenario: Another user's home
- **WHEN** `worktrees_dir` is `~bob/trees`
- **THEN** every command and query on the project fails with "worktrees_dir `~bob/trees` is not supported: use an absolute path, `~`, a path starting with `~/`, or one relative to the repository" and nothing is created

### Requirement: Agent defaults
Each `[agent]` key SHALL take its default when missing: `command = "claude"`,
`timeout_minutes = 60`, `allowed_tools = ["Read", "Edit", "Write", "Glob", "Grep",
"Bash(git *)", "Bash(gh *)", "Bash(factory *)", "Bash(openspec *)"]`, and no `model`,
`effort`, `tools` or `mcp_servers`.

#### Scenario: Partial agent table
- **WHEN** `[agent]` declares only `model = "opus"`
- **THEN** the command is `claude`, the timeout 60 minutes, the default tools apply and the model is `opus`
- **AND** no effort, tools or MCP servers are set

### Requirement: Allowed tools in effect
The tools a phase's agent may use SHALL be that phase's `allowed_tools` (see "Per-phase
agent settings") in order, then `Bash(<program> *)` for the program of every declared
check command (phases planning, building, verification, publishing; checks in the order
written within a phase), then of `build`, `test`, `lint`, keeping only the first
occurrence of each. A command's program SHALL be its first word after skipping one
leading `!` word and then any leading `NAME=value` words, words split as the shell splits
them (quotes group a value with spaces); a command whose quotes do not balance is split
on whitespace. A command with no word left, or whose program would be `!`, SHALL add no
tool. The allowed tools in effect of `[agent]` are computed the same way from
`[agent] allowed_tools`.

#### Scenario: Programs of declared commands are allowed
- **WHEN** `allowed_tools = ["Read"]` and `[commands] build = "cargo build"`, `test = "cargo test"`
- **THEN** the allowed tools in effect are `Read`, `Bash(cargo *)`

#### Scenario: Negated and prefixed commands
- **WHEN** `allowed_tools = ["Read"]` and building declares `no todos` = `! grep -r TODO src` then `tests` = `RUST_LOG=debug FOO=1 cargo test`
- **THEN** the allowed tools in effect are `Read`, `Bash(grep *)`, `Bash(cargo *)`

#### Scenario: Quoted variable value
- **WHEN** `allowed_tools = ["Read"]` and `[commands] lint = "RUSTFLAGS=\"-D warnings\" cargo clippy"`
- **THEN** the allowed tools in effect are `Read`, `Bash(cargo *)`

#### Scenario: Negation out of place
- **WHEN** `allowed_tools = ["Read"]` and building declares `twice` = `! ! grep x` then `late` = `FOO=1 ! grep x`
- **THEN** the allowed tools in effect are `Read`

#### Scenario: Nothing but a prefix
- **WHEN** `allowed_tools = ["Read"]` and building declares `odd` = `FOO=1`
- **THEN** the allowed tools in effect are `Read`

#### Scenario: A phase's list replaces the shared one
- **WHEN** `[agent] allowed_tools = ["Read", "Edit"]`, `[building.agent] allowed_tools = ["Read", "Bash(npm *)"]` and `[commands] test = "cargo test"`
- **THEN** building's allowed tools in effect are `Read`, `Bash(npm *)`, `Bash(cargo *)`
- **AND** planning's are `Read`, `Edit`, `Bash(cargo *)`

### Requirement: Configuration query
`config` SHALL return the configuration in effect with JSON fields `base_branch`, `plan`,
`planning_playbook`, `building_playbook`, `verification_playbook`,
`publishing_playbook`, `revise_playbook`, `planning_checks`, `building_checks`,
`verification_checks`, `publishing_checks`, `revise_checks`, `auto_merge`,
`human_paths`, `human_checks`, `bots`, `max_rounds`, `poll_secs`, `merge_method` (null
when not set), `build`, `test`, `lint`, `agent_command`, `agent_model`,
`agent_timeout_minutes` and `agent_allowed_tools` (`[agent]`'s allowed tools in effect),
and `phase_agents`: an object with keys `planning`, `building`, `verification`,
`publishing` and `revise`, in that order, each `{model, effort, timeout_minutes,
allowed_tools, tools, mcp_servers}` with the phase's agent settings, `allowed_tools`
being the phase's allowed tools in effect, and a setting that is not set being `null`.

#### Scenario: Text form
- **WHEN** `factory config` runs in an initialised repository with no playbooks or commands
- **THEN** each playbook, plan, build, test and lint shows `(not declared)`
- **AND** it shows `auto merge:            never`, `max rounds:            3`, `poll:                  60 seconds` and `merge method:          (the repository's first)`, then each human path, human check and bot
- **AND** it shows `agent command:         claude`, `agent timeout:         60 minutes` and the allowed tools joined by ", "
- **AND** an agent model line appears only when a model is set, and each declared check shows as "<phase> check:  <name>: <command>"
- **AND** it ends, for each agent phase in order, with `<phase> agent:` and `<phase> may use:`, each label padded to 23 characters

#### Scenario: Phase agents in the text form
- **WHEN** `[agent]` sets no model, `allowed_tools = ["Read"]` and no command is declared, and `[building.agent]` has `model = "sonnet"`, `effort = "medium"`, `timeout_minutes = 90`, `tools = ["Read", "Bash"]` and `mcp_servers = []`
- **THEN** it shows `planning agent:        default model, 60 minutes` then `planning may use:      Read`
- **AND** `building agent:        sonnet, 90 minutes, effort medium, tools Read, Bash, mcp servers (none)` then `building may use:      Read`

#### Scenario: Phase agents in JSON
- **WHEN** `factory config --json` runs with `[agent] model = "opus"` and `[building.agent] model = "sonnet"`, `mcp_servers = ["playwright"]`
- **THEN** `phase_agents.building` is `{"model": "sonnet", "effort": null, "timeout_minutes": 60, "allowed_tools": [<building's allowed tools in effect>], "tools": null, "mcp_servers": ["playwright"]}`
- **AND** `phase_agents.planning.model` is `opus` and `agent_model` is `opus`

#### Scenario: Not initialised
- **WHEN** `factory config` runs in a repository with no configuration
- **THEN** it fails with code `not-initialised` and message "the factory is not initialised in this repository; run `factory init`"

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

### Requirement: Single configuration file
The configuration in effect for a project SHALL be its project home's `config.toml` and
nothing else. A `.factory/config.toml` in the repository SHALL NOT be read.

#### Scenario: Committed file is not read
- **WHEN** the project home's config says `base_branch = "main"` and the repository has `.factory/config.toml` with `base_branch = "trunk"`
- **THEN** `factory config` shows base branch `main`

#### Scenario: Only a committed file
- **WHEN** the repository has `.factory/config.toml` and the project home has no `config.toml`
- **THEN** `factory config` fails with code `not-initialised`

### Requirement: Reserved project name
A repository whose main checkout's directory is named `playbooks` SHALL NOT be a
project, since its project home would be the shared playbooks folder. Every command and
query on it, `init` included, SHALL fail and write nothing.

#### Scenario: Repository named playbooks
- **WHEN** `factory init` runs in `/code/playbooks`
- **THEN** it fails with "a repository named `playbooks` cannot be a project: <home>/playbooks holds the shared playbooks; rename the repository's directory" and nothing is written

### Requirement: Per-phase agent settings
Each of `[planning]`, `[building]`, `[verification]` and `[publishing]` MAY hold an `agent` table (`[building.agent]`) with any of `model`, `effort`, `timeout_minutes`, `allowed_tools`, `tools` and `mcp_servers`. A phase's agent settings SHALL be each key its table sets, else `[agent]`'s value of that key. `command` SHALL be read from `[agent]` only. A phase with no such table SHALL use `[agent]`'s settings.

#### Scenario: Override and inherit
- **WHEN** `[agent]` has `model = "opus"`, `timeout_minutes = 60` and `allowed_tools = ["Read"]`, and `[building.agent]` has `model = "sonnet"` and `effort = "medium"`
- **THEN** building's agent settings are model `sonnet`, effort `medium`, timeout 60 minutes and allowed tools `Read`
- **AND** planning's are model `opus`, no effort, timeout 60 minutes and allowed tools `Read`

#### Scenario: Empty lists are set
- **WHEN** `[agent]` has `mcp_servers = ["playwright"]` and `[building.agent]` has `mcp_servers = []` and `tools = []`
- **THEN** building's MCP servers are the empty list and its tools the empty list, while planning's MCP servers are `playwright` and its tools are not set

#### Scenario: Command per phase ignored
- **WHEN** `[building.agent]` has `command = "other"`
- **THEN** building's agent runs `[agent] command`, as every unknown key is ignored
