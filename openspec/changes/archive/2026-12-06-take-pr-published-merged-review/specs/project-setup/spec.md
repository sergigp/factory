## MODIFIED Requirements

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
