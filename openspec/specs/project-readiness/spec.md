# project-readiness Specification

## Purpose
Defines when a project is ready to run tasks: the factory's own dependencies, the programs its declared checks and commands use, and a playbook for every phase. Also defines how readiness is reported and how often it is checked.
Which actions a project that is not ready refuses is in `task-lifecycle`, `agent-runs` and `scheduler`. How clients see readiness is in `project-setup`, `http-api`, `live-events`, `desktop-board` and `desktop-task-screen`.

## Requirements

### Requirement: Ready project
A project SHALL be ready when nothing is missing from its readiness. Readiness SHALL be reported as `{ready, missing}`: `missing` is a list of sentences, each naming one missing thing and how to fix it, and `ready` is true only when `missing` is empty. The checks SHALL run on the factory server's machine, with the server's own `PATH`.

#### Scenario: Everything there
- **WHEN** `git`, `gh` and `claude` are installed, `gh` is logged in, every declared program is on the `PATH` and every agent phase has a playbook that resolves
- **THEN** the project's readiness is `{"ready": true, "missing": []}`

### Requirement: What readiness checks
Readiness SHALL list what is missing in this order:
1. `git` is not on the `PATH`;
2. the agent's command cannot be run;
3. `gh` cannot be run, is not logged in, or its login cannot be checked (`gh auth status` fails for another reason or does not answer in time; see `worktrees-and-pull-requests`);
4. a config value that would break a run: each `timeout_minutes` under 1, `[agent]` first, then each phase's `agent` table in phase order ("`timeout_minutes` under [<table>] must be at least 1"); then each name in an `mcp_servers` that Claude Code's MCP config does not define (see `agent-runs`), in the same table order and in the order written ("MCP server `<name>` in `mcp_servers` under [<table>] is not in Claude Code's MCP config; add it with `claude mcp add`, or remove it"), or, when a table sets a non-empty `mcp_servers` and that config cannot be read, one item "could not read Claude Code's MCP config: <reason>";
5. each program of a declared check or command that cannot be found, in the order they are written;
6. the playbook of each agent phase that does not resolve, in phase order.

A run-time item SHALL use the same sentence the run preflight used before.

#### Scenario: Fresh init
- **WHEN** a project's config was just written by `init` and `git`, `gh` (logged in) and `claude` are installed
- **THEN** `missing` is exactly "no playbook declared for planning; set `playbook` under [planning] in the config", then the same for building, verification and publishing

#### Scenario: Everything missing
- **WHEN** `claude` is not installed, `gh` is not logged in, `[commands] test = "cargo test"` and `cargo` is not on the `PATH`, and verification's playbook `rust-audit` does not exist
- **THEN** `missing` lists, in this order: "the agent's command `claude` was not found; install it, or set `command` under [agent] in the config", "`gh` is not logged in to GitHub; run `gh auth login`", the `cargo` item, then "playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"

#### Scenario: Missing git
- **WHEN** `git` is not on the server's `PATH`
- **THEN** `missing` starts with "`git` was not found in the factory server's PATH; install it"

#### Scenario: Invalid per-phase agent values
- **WHEN** `[agent] timeout_minutes = 0`, `[building.agent]` has `timeout_minutes = 0` and `mcp_servers = ["playwright", "nope"]`, and Claude Code's MCP config defines only `playwright`
- **THEN** `missing` lists, in this order, "`timeout_minutes` under [agent] must be at least 1", "`timeout_minutes` under [building.agent] must be at least 1", then "MCP server `nope` in `mcp_servers` under [building.agent] is not in Claude Code's MCP config; add it with `claude mcp add`, or remove it"
- **AND** a task run on the project fails with `project-not-ready` and starts no agent

#### Scenario: Unreadable MCP config
- **WHEN** `[publishing.agent] mcp_servers = ["playwright"]` and `.claude.json` is not valid JSON
- **THEN** `missing` has one item starting with "could not read Claude Code's MCP config: "

#### Scenario: No MCP servers named
- **WHEN** no table sets a non-empty `mcp_servers` and `.claude.json` is not valid JSON
- **THEN** nothing about MCP servers is missing

### Requirement: Programs of declared commands
For each check of a phase and each of `[commands]` `build`, `test` and `lint`, readiness SHALL take the program the shell would run first: the first word after a leading `!` and any `NAME=value` assignments. It SHALL say "`<program>`, run by <where>, was not found in the factory server's PATH (<PATH>)", once per program, naming the first declaration that uses it. <where> is "the <phase> check '<name>'" or "the <name> command".

#### Scenario: Missing toolchain
- **WHEN** `[commands] build = "cargo build"` and `test = "cargo test"` are declared and `cargo` is not on the server's `PATH` `/usr/bin:/bin`
- **THEN** `missing` has exactly one item for it: "`cargo`, run by the build command, was not found in the factory server's PATH (/usr/bin:/bin)"

#### Scenario: Negation and variables
- **WHEN** a check is `! FOO=1 grep -r TODO src` and `grep` is on the `PATH`
- **THEN** nothing is missing for it

### Requirement: Programs that are not looked up
Readiness SHALL NOT look up a first word that is a shell builtin or keyword (`cd`, `export`, `set`, `unset`, `source`, `.`, `:`, `exec`, `eval`, `exit`, `command`, `type`, `time`, `read`, `trap`, `wait`, `umask`, `ulimit`, `alias`, `local`, `return`, `shift`, `test`, `[`, `[[`, `true`, `false`, `if`, `for`, `while`, `until`, `case`), and SHALL NOT look further into the command.

#### Scenario: Builtin first
- **WHEN** a check is `cd web && npm test` and `npm` is not installed
- **THEN** nothing is missing for that check

### Requirement: Programs written with a path
A program written with a `/` SHALL be found when that file exists: an absolute path as it is, a relative one from the repository's main checkout.

#### Scenario: Script in the repository
- **WHEN** a check is `./scripts/check.sh` and the repository has `scripts/check.sh`
- **THEN** nothing is missing for it, whatever the server's working directory

#### Scenario: Script that is not there
- **WHEN** a check is `./scripts/check.sh` and the repository has no such file
- **THEN** `missing` has "`./scripts/check.sh`, run by the <phase> check '<name>', was not found in the factory server's PATH (<PATH>)"

### Requirement: Commands the shell must read first
Readiness SHALL NOT look up a first word that opens a subshell or group (starts with `(` or `{`), nor one the shell expands (contains `$` or starts with `~`), and SHALL NOT look further into the command: the factory cannot tell what the shell would run.

#### Scenario: Subshell
- **WHEN** a check is `(cd web && npm run lint)` and `npm` is not installed
- **THEN** nothing is missing for that check

#### Scenario: Expanded path
- **WHEN** `[commands] lint = "~/bin/golangci-lint run"` or `test = "$CARGO test"`
- **THEN** nothing is missing for it

### Requirement: Every phase needs a playbook
Readiness SHALL require a playbook that resolves for every agent phase (planning, building, verification, publishing, revise), whatever phase the project's tasks are in.

#### Scenario: Only publishing lacks a playbook
- **WHEN** planning, building, verification and revise declare playbooks that exist and publishing declares none
- **THEN** the project is not ready, also for a task in planning, and `missing` is "no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: A project from before revise
- **WHEN** a project declares playbooks for planning, building, verification and publishing only
- **THEN** the project is not ready and `missing` is "no playbook declared for revise; set `playbook` under [revise] in the config"

### Requirement: When readiness is checked
Readiness SHALL be checked afresh whenever it is asked for: by a command it can refuse, on a scheduler pass, or by a read that reports it. The only exception is the `gh` login, which SHALL be checked at most once every 60 seconds for the whole server and reused by every project in between.

#### Scenario: Playbook added
- **WHEN** a project is not ready only because a playbook is missing, and the playbook file is then created
- **THEN** the next command, pass or read finds the project ready

#### Scenario: Repository gone
- **WHEN** project `api`'s repository folder is gone, `gh` is logged in, and project `todo-cli` is checked after `api` within 60 seconds
- **THEN** `todo-cli` has no `gh` item: the login is asked from a folder no project owns

#### Scenario: gh logged in again
- **WHEN** `gh` was found logged out and is then logged in
- **THEN** readiness finds it logged in within 60 seconds, with no restart

### Requirement: A project that is not ready refuses to start
A command refused because its project is not ready SHALL fail with code `project-not-ready` and "project '<project>' is not ready: <missing joined by '; '>", changing nothing.

#### Scenario: Refusal message
- **WHEN** `plan` is sent in project `yarrtube`, whose only missing items are the 4 undeclared playbooks
- **THEN** it fails with `project-not-ready` and "project 'yarrtube' is not ready: no playbook declared for planning; set `playbook` under [planning] in the config; …" with the 4 items in phase order
