# Proposal

## Why

Some values in a project's `config.toml` lead to surprising or unsafe behaviour:
checks run in a different order from the one written, a zero timeout kills every agent
at once, odd check commands grant the agent the wrong tools, some `worktrees_dir`
values land in the wrong place, a repository named `playbooks` takes over the shared
playbooks folder, and two sessions can share a log. The docs also misstate when a
missing playbook stops a run.

## What Changes

- Declared phase checks run, and are shown by `config` and the gate, in the order they
  are written in `config.toml`, not ordered by name.
- `[agent] timeout_minutes = 0` makes `run` refuse to start (`not-ready-to-run`)
  instead of killing the agent as timed out.
- The allowed tools derived from check commands split the command as the shell does
  (quoted values with spaces stay one word), then skip one leading `!` and leading
  `NAME=value` words to find the program; a command with no program left adds no tool.
- `worktrees_dir = "~"` means `$HOME`; a value starting with `~<user>` is refused with
  a clear error. Relative paths still resolve against the repository root.
- A repository whose directory is named `playbooks` is refused as a project, since its
  project home would be the shared playbooks folder.
- A second session of the same phase started in the same second logs to
  `<ts>-<phase>-2.jsonl` (then `-3`, …) instead of appending to the first's log.
  Existing logs are read as before. `logs` lists such sessions in the order they
  started, and the board reads their phase.
- Docs only: README and the comment `init` writes say a run refuses while the task's
  phase or any later phase has no playbook (the behaviour is intended and unchanged);
  README warns that a relative `worktrees_dir` puts worktrees inside the repository.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-setup`: worktrees directory (`~`, `~user`), allowed tools in effect (check
  order, program detection), a repository named `playbooks` is refused.
- `phase-gates`: declared checks run in written order.
- `agent-runs`: readiness refuses a zero timeout; same-second session logs get their
  own file, listed in session order.
- `desktop-task-screen`: a numbered session log keeps its phase.

## Impact

- `factory-core`: config types (phase checks map), allowed tools, config view,
  config repository (playbooks guard), factory paths (worktrees dir, session log name),
  task runner (readiness, log path), wiring.
- Dependencies: `indexmap` (serde), `shlex`. The `toml` crate already reads tables in document order.
- No HTTP, CLI flag or stored-file format change. `config` JSON keeps its shape; only
  the order of keys inside `*_checks` changes. Log files of earlier sessions are
  untouched.
- Desktop app: the session log name parser.
- Docs: README configuration section and `init`'s config comment.

```mermaid
---
title: Modules touched
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  subgraph core[factory-core]
    phase_config[PhaseConfig]:::changed
    factory_config[FactoryConfig allowed tools]:::changed
    config_view[ConfigView]:::changed
    toml_repo[TomlConfigRepository]:::changed
    paths[FactoryPaths]:::changed
    runner[TaskRunner]:::changed
    wiring[wiring locate]:::changed
    gate[GateChecker]
  end
  subgraph clients[clients]
    cli[factory-cli]
    server[factory-server]
  end
  phase_config --> factory_config --> config_view
  factory_config --> gate
  factory_config --> runner
  paths --> runner
  paths --> wiring
  toml_repo --> wiring
  config_view --> cli
  config_view --> server
```

Colours: green = new, yellow = changed, red = removed, plain = unchanged.
