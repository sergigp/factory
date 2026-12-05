# Proposal

## Why

`[agent]` applies to every phase, so building (52% of spend) cannot run on Sonnet while
planning stays on Opus, effort cannot be lowered for one phase, and Playwright's MCP
schemas are loaded into every session's fixed prompt (about 11% of all cost) even where
nothing uses them.

## What Changes

- A phase may declare a `[<phase>.agent]` table (`[planning.agent]`, `[building.agent]`,
  `[verification.agent]`, `[publishing.agent]`). Each key it sets replaces `[agent]`'s;
  each key it leaves out keeps `[agent]`'s. `command` stays `[agent]`-only.
- New keys, valid in `[agent]` and in a phase's table: `effort` (passed as
  `--effort <level>`), `tools` (passed as `--tools <names joined by ",">`, `""` when
  empty), `mcp_servers` (passes `--strict-mcp-config`, plus `--mcp-config` with only the
  named servers taken from Claude Code's MCP config when the list is not empty). Left out,
  no flag is passed. `model`, `timeout_minutes` and `allowed_tools` can be overridden per
  phase.
- A phase's `allowed_tools` replaces `[agent]`'s list. The programs of every declared
  check and command are still added on top, in every phase, as today.
- Each session's command line is built from its phase's resolved settings; nothing comes
  from the runner's construction any more.
- A zero `timeout_minutes` under a phase's table, and an MCP server name Claude Code's
  config does not have, make the project not ready (as `[agent]`'s zero timeout does
  today), naming the table and the key. The config still loads and shows.
- `factory config` and `factory config --json` (`phase_agents`) show each phase's
  resolved agent settings.
- Each session log starts with one `factory_session` line recording the phase and its
  resolved model, effort, tools and MCP servers.
- `scripts/cost-report.py` is added to the repository and its per-phase table gets a
  "Models" column (each model's share of the phase's cost).
- A config with no `[<phase>.agent]` and none of the new keys runs every agent with
  exactly today's arguments.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-setup`: configuration keys gain the per-phase agent tables and the `effort`,
  `tools` and `mcp_servers` keys; allowed tools in effect are per phase; the
  configuration query shows each phase's resolved agent settings.
- `agent-runs`: the agent command line comes from the phase's resolved settings and gains
  `--effort`, `--tools` and the MCP flags; each session log starts with the factory's
  session record.
- `project-readiness`: the config values that would break a run include each phase's
  zero timeout and unknown MCP server names.

## Impact

- `crates/factory-core`: config types (`[agent]`, phase tables, resolved settings),
  `ReadinessChecker`, `TaskRunner::session_for`, `AgentSession`, `ClaudeAgentRunner`
  (arguments and the log's first line), a new adapter reading Claude Code's MCP config,
  `ConfigView`, the composition root.
- `crates/factory-cli`: `factory config` output (through `ConfigView`).
- HTTP API: the config query's JSON gains `phase_agents` (additive).
- Stored files: session logs gain a first `factory_session` JSON line; the board's
  transcript already leaves unknown message types out. `config.toml` gains optional
  tables and keys; existing files read as before.
- `scripts/cost-report.py`: new in the repository (it was an untracked file).
- Docs: README's config section, `docs/how-it-works.md`'s allowlist row.
- The desktop app has no config view: unchanged.

```mermaid
---
title: Modules the change touches (green = new, yellow = changed, plain = unchanged caller)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph core[crates/factory-core]
    config[domain/config]:::changed
    session[domain/agent/agent_session]:::changed
    mcp[domain/agent/mcp_server]:::new
    readiness[services/readiness_checker]:::changed
    runner[services/task_runner]:::changed
    claude[repositories/claude_agent_runner]:::changed
    mcprepo[repositories/claude_mcp_server_repository]:::new
    view[views/config_view]:::changed
    wiring[wiring]:::changed
  end
  subgraph clients[clients]
    cli[factory-cli config]
    server[factory-server routes]
    board[desktop board readiness]
  end
  script[scripts/cost-report.py]:::new
  cli --> view
  server --> view
  board --> readiness
  runner --> claude
  runner --> mcprepo
  readiness --> mcprepo
  claude --> script
```

## Evidence

- A terminal session: `factory config` on a project with `[building.agent] model =
  "sonnet"`, `effort = "medium"`, `mcp_servers = []`, showing building's resolved
  settings next to the other phases'.
- The first line of a building session log written with that config, and the arguments
  the agent received (from a stand-in agent script), showing `--model sonnet --effort
  medium --strict-mcp-config` and no `--mcp-config`.
- `scripts/cost-report.py --root <fixture>` output showing the per-phase "Models"
  column.

## Manual checks for the reviewer

- Run one real task phase with `[building.agent] mcp_servers = []` and a real `claude`:
  the session's `system` `init` line lists no MCP server, and with
  `mcp_servers = ["playwright"]` it lists `playwright` only.
