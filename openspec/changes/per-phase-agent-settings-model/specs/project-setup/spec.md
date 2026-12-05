# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Configuration keys
The configuration SHALL be TOML with top-level `repository` (optional), `base_branch`
(required) and `worktrees_dir` (optional); optional tables `[planning]`, `[building]`,
`[verification]`, `[publishing]` each with `playbook`, `checks` (gate name to shell
command) and an optional `agent` table (see "Per-phase agent settings"), plus `plan` in
`[planning]`; `[commands]` with optional `build`, `test`, `lint`; and `[agent]`. Unknown
keys SHALL be ignored. Playbook names, commands and agent setting values SHALL NOT be
validated on read.

#### Scenario: Minimal config
- **WHEN** a config contains only `base_branch = "main"`
- **THEN** no phase declares a playbook or checks, no command is declared, and the agent defaults apply

#### Scenario: Unusable config
- **WHEN** the config in effect is not valid TOML or lacks `base_branch`
- **THEN** every command and query on the project fails, naming the file that could not be parsed

#### Scenario: Plan path and task placeholder
- **WHEN** `[planning] plan = "openspec/changes/{task}"` and the task is `add-due-dates`
- **THEN** the task's plan is `openspec/changes/add-due-dates` inside its worktree
- **AND** `{task}` in a check command is likewise replaced by the slug

#### Scenario: Invalid agent values still load
- **WHEN** `[building.agent]` has `timeout_minutes = 0` and `mcp_servers = ["nope"]`
- **THEN** `factory config` shows the configuration, and the project is not ready (see `project-readiness`)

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
`publishing_playbook`, `planning_checks`, `building_checks`, `verification_checks`,
`publishing_checks`, `build`, `test`, `lint`, `agent_command`, `agent_model`,
`agent_timeout_minutes` and `agent_allowed_tools` (`[agent]`'s allowed tools in effect),
and `phase_agents`: an object with keys `planning`, `building`, `verification` and
`publishing`, in that order, each `{model, effort, timeout_minutes, allowed_tools,
tools, mcp_servers}` with the phase's agent settings, `allowed_tools` being the phase's
allowed tools in effect, and a setting that is not set being `null`.

#### Scenario: Text form
- **WHEN** `factory config` runs in an initialised repository with no playbooks or commands
- **THEN** each playbook, plan, build, test and lint shows `(not declared)`
- **AND** it shows `agent command:         claude`, `agent timeout:         60 minutes` and the allowed tools joined by ", "
- **AND** an agent model line appears only when a model is set, and each declared check shows as "<phase> check:  <name>: <command>"
- **AND** it ends, for each phase in order, with `<phase> agent:` and `<phase> may use:`, each label padded to 23 characters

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
