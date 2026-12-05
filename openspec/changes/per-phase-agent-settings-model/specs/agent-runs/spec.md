# Spec Delta

## ADDED Requirements

### Requirement: MCP servers of a session
When the phase's `mcp_servers` is set, its session SHALL load only the named servers, each defined as in Claude Code's MCP config: the first of `projects["<repository root>"].mcpServers` in `.claude.json`, `mcpServers` in the repository root's `.mcp.json`, then top-level `mcpServers` in `.claude.json`. `.claude.json` SHALL be `$CLAUDE_CONFIG_DIR/.claude.json` when that variable is set, else `$HOME/.claude.json`. A missing file SHALL define no server.

#### Scenario: Local scope wins
- **WHEN** `playwright` is defined both under `projects["/code/todo-cli"].mcpServers` and at the top level of `.claude.json`, and building's `mcp_servers = ["playwright"]`
- **THEN** the building session gets the definition from `projects["/code/todo-cli"]`

#### Scenario: Project file
- **WHEN** `docs` is defined only in `/code/todo-cli/.mcp.json` and building's `mcp_servers = ["docs"]`
- **THEN** the building session gets that definition

### Requirement: Session start record
The first line of each session log SHALL be the JSON object `{"type": "factory_session", "phase", "model", "effort", "tools", "mcp_servers"}` with the phase and its agent settings (`mcp_servers` by name), a setting that is not set being `null`. What the agent prints SHALL follow it. A session that is not started SHALL create no log.

#### Scenario: Record of a building session
- **WHEN** a building session starts with model `sonnet`, effort `medium`, no tools set and `mcp_servers = []`
- **THEN** its log's first line is `{"type":"factory_session","phase":"building","model":"sonnet","effort":"medium","tools":null,"mcp_servers":[]}`

#### Scenario: Transcript leaves it out
- **WHEN** the board shows the transcript of that session
- **THEN** nothing is shown for the `factory_session` line

## MODIFIED Requirements

### Requirement: Agent command line
Each agent session SHALL run `[agent] command` with the arguments `--print
<instructions> --output-format stream-json --verbose --permission-mode dontAsk
--allowedTools <the phase's allowed tools in effect joined by ","> --add-dir <project
home>/tasks/<slug>`, then, from the phase's agent settings (see `project-setup`), in this
order: `--model <model>` only when a model is set; `--effort <effort>` only when an
effort is set; `--tools <tools joined by ",">` only when tools are set (an empty
argument for the empty list); `--strict-mcp-config` only when `mcp_servers` is set,
followed by `--mcp-config <JSON {"mcpServers": {<name>: <definition>, ...}}>` with the
named servers in the order written, only when that list is not empty. A named server
that is not defined makes the project not ready (see `project-readiness`), so no agent
starts. Values SHALL be
passed as written.

#### Scenario: Command line
- **WHEN** an agent runs with instructions "do the phase", allowed tools `Read`, `Bash(git *)` and model `opus`
- **THEN** its arguments are `--print`, `do the phase`, `--output-format`, `stream-json`, `--verbose`, `--permission-mode`, `dontAsk`, `--allowedTools`, `Read,Bash(git *)`, `--add-dir`, `<task dir>`, `--model`, `opus`

#### Scenario: No per-phase settings
- **WHEN** a config has no `[<phase>.agent]` table and none of `effort`, `tools`, `mcp_servers`
- **THEN** every phase's agent gets exactly the arguments of "Command line", with `--model` only when `[agent] model` is set

#### Scenario: Building on Sonnet without MCP servers
- **WHEN** `[agent] model = "opus"` and `[building.agent]` has `model = "sonnet"`, `effort = "medium"` and `mcp_servers = []`
- **THEN** the building agent's arguments end with `--model`, `sonnet`, `--effort`, `medium`, `--strict-mcp-config`, with no `--mcp-config`
- **AND** the planning agent's end with `--model`, `opus`

#### Scenario: Named MCP servers and tools
- **WHEN** publishing's `mcp_servers = ["playwright"]`, `playwright` is defined as `{"command": "npx", "args": ["@playwright/mcp"]}` and publishing's `tools = ["Read", "Bash"]`
- **THEN** the publishing agent's arguments end with `--tools`, `Read,Bash`, `--strict-mcp-config`, `--mcp-config` and a JSON argument equal to `{"mcpServers":{"playwright":{"command":"npx","args":["@playwright/mcp"]}}}` (the order of a definition's own keys is not significant)

#### Scenario: No tools
- **WHEN** building's `tools = []`
- **THEN** the building agent's arguments include `--tools` followed by an empty argument

### Requirement: Agent session end
The system SHALL describe how a session ended as "the agent ended" (status 0), "the agent exited with status <n>", "the agent was killed" (ended by a signal), "the agent ran out of time and was stopped", or, for a session that hit the usage limit (see "Usage limit recognised"), "the agent hit the Claude usage limit, which resets at <reset time as RFC 3339 UTC, to the second, with `Z`>" or "the agent hit the Claude usage limit" when its reset time is unknown. A session still running after its phase's `timeout_minutes` (see `project-setup`) SHALL have its whole process group killed with SIGKILL and count as timed out.

#### Scenario: Timeout
- **WHEN** an agent runs past its timeout
- **THEN** it and every process of its group are killed and the session is timed out

#### Scenario: Error exit
- **WHEN** the agent exits with status 3
- **THEN** the session ended "the agent exited with status 3" and its stderr is in its log

#### Scenario: Phase timeout
- **WHEN** `[agent] timeout_minutes = 60` and `[building.agent] timeout_minutes = 90`
- **THEN** a building session is stopped after 90 minutes and a planning session after 60
