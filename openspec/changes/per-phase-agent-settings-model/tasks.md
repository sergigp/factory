# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names: `PhaseAgentConfig`, `AgentSettings`, `DeclaredMcpServer`, `McpServer`, the new `AgentConfig` keys, `PhaseConfig::agent` and `with_agent`, `FactoryConfig::agent_settings` / `invalid_agent_values` / `declared_mcp_servers`, the new `AgentSession` fields, `McpServerRepository` + `ClaudeMcpServerRepository` (+ `on_this_machine`, `claude_config_file`) + `FakeMcpServerRepository` (`with`, `empty`, `unreadable`), `ClaudeAgentRunner::new(command)` taking `--model` from the session, `PhaseAgentView`, `ConfigView::phase_agents`, `Ports::mcp_servers`, the new `ReadinessChecker::new` and `TaskRunner::new` parameters. Wire `ClaudeMcpServerRepository::on_this_machine(paths.root())` in `MachineWiring::ports`, the fake in every test `Ports`, `FakeMcpServerRepository::empty()` in `test_support::readiness_checker`. Trivial bodies: `agent_settings` returns `[agent]`'s values with `allowed_tools()`, `invalid_agent_values` returns `[agent]`'s zero-timeout sentence only, `declared_mcp_servers` returns `vec![]`, `phase_agents` is empty, `find` returns `Ok(None)`, no session record is written. Existing test builders get the new fields' defaults (`None`, `PhaseAgentConfig::default()`, empty `phase_agents`). Done when `cargo build` passes and every existing test passes.

## Behaviour

- [x] `it_should_show_each_phases_agent_settings` (cli/config.rs): `FactoryConfig::agent_settings` lays the phase's table over `[agent]`; `ConfigView::phase_agents` holds the four agent phases in order.
- [x] `it_should_read_a_phases_agent_table_from_the_config_file` (cli/config.rs): `[<phase>.agent]` and `[agent]`'s `effort`, `tools`, `mcp_servers` read from TOML; empty lists stay `Some([])`.
- [x] `it_should_replace_the_allowed_tools_of_a_phase_that_declares_its_own` (cli/config.rs): a phase's `allowed_tools` replaces `[agent]`'s; every declared program still added.
- [x] `it_should_ignore_a_command_under_a_phases_agent_table` (cli/config.rs): `command` under a phase's table is ignored.
- [x] `it_should_show_a_config_whose_agent_values_are_invalid` (cli/config.rs): zero timeout and unknown MCP server under a phase's table still load and show.
- [ ] `it_should_show_each_phases_agent_in_the_text_form` (views/config_view.rs): `<phase> agent:` and `<phase> may use:` lines after `agent may use:`; update the two existing text-form tests with the phases' lines.
- [ ] `it_should_list_a_zero_timeout_of_each_agent_table_in_order` (readiness_checker.rs): `FactoryConfig::invalid_agent_values` covers every table, in place of `AgentConfig::check_timeout`.
- [ ] `it_should_list_each_mcp_server_claude_code_does_not_define` (readiness_checker.rs): `declared_mcp_servers` plus `missing_mcp_servers` through the port.
- [ ] `it_should_list_an_unreadable_mcp_config_once` (readiness_checker.rs): one item for a port failure.
- [ ] `it_should_not_read_the_mcp_config_if_no_table_names_a_server` (readiness_checker.rs): no lookup without a non-empty `mcp_servers`.
- [ ] `it_should_start_every_agent_with_the_shared_settings_without_phase_tables` (task_runner.rs): `session_for` takes model, effort, tools, MCP, allowed tools and timeout from `agent_settings`.
- [ ] `it_should_start_each_phases_agent_with_its_own_settings` (task_runner.rs): each phase's session gets its own settings.
- [ ] `it_should_give_a_session_its_mcp_servers_in_the_order_written` (task_runner.rs): `mcp_definitions` resolves each name through the port, in order.
- [ ] `it_should_refuse_to_run_with_a_zero_timeout_in_a_phases_agent_table` (task_runner.rs): `project-not-ready` naming `[verification.agent]`, no agent started, task unchanged.
- [ ] Cost report (no suite covers `scripts/`; checked in `## Verification`): add `scripts/cost-report.py` (copy of the untracked `/home/sergigp/dev/factory/scripts/cost-report.py`, executable): read the `factory_session` line's model in `session_of`, accept `<stamp>-<phase>-<n>.jsonl` logs, and add a "Models" column to the "Per phase" table (`model_of`: the record's model, else the session's reported model, else `unknown`; `model_shares`: each model with its share of the phase's cost, highest first, joined by " · ").

## Adapters

- [ ] `ClaudeAgentRunner`: `it_should_pass_no_setting_flag_a_session_does_not_set` — arguments end with `--add-dir <task dir>` when nothing is set.
- [ ] `ClaudeAgentRunner`: `it_should_pass_the_sessions_effort_tools_and_mcp_servers_after_the_model` — `--effort`, `--tools`, `--strict-mcp-config`, `--mcp-config` in order; `mcp_config` keeps the names' order.
- [ ] `ClaudeAgentRunner`: `it_should_pass_only_strict_mcp_config_for_no_mcp_servers`.
- [ ] `ClaudeAgentRunner`: `it_should_pass_an_empty_tools_argument_for_no_tools`.
- [ ] `ClaudeAgentRunner`: `it_should_start_the_log_with_the_sessions_settings` — `write_session_record` writes the first line; update `it_should_run_the_agent_in_the_worktree_and_log_what_it_prints` and every other test asserting a whole log to expect it.
- [ ] `ClaudeMcpServerRepository`: `it_should_find_a_server_of_the_local_scope_first`.
- [ ] `ClaudeMcpServerRepository`: `it_should_find_a_server_of_the_project_file`.
- [ ] `ClaudeMcpServerRepository`: `it_should_find_a_server_of_the_user_scope`.
- [ ] `ClaudeMcpServerRepository`: `it_should_find_nothing_without_the_files`.
- [ ] `ClaudeMcpServerRepository`: `it_should_fail_to_read_a_config_that_is_not_json`.
- [ ] `ClaudeMcpServerRepository`: `it_should_take_the_claude_config_dir_over_home` (`claude_config_file`).

## End to end

- [ ] `e2e-tests/tests/happy-path.spec.js` step: the stand-in agent (`e2e-tests/fakes/agent.mjs`) writes its arguments to `$E2E_STATE/arguments/<phase>.json`; a helper in `e2e-tests/helpers/factory.js` appends `[building.agent]` (`model = "sonnet"`, `effort = "medium"`, `mcp_servers = []`) to the config before the task starts; after publishing, assert building's arguments end with `--model sonnet --effort medium --strict-mcp-config`, planning's have no `--model`, and the first line of the building log under `<home>/todo-cli/tasks/add-due-dates/logs/agents/` is its `factory_session` record.

## Documentation

- [ ] README's config section: `[<phase>.agent]` with the example of the brief, the `effort`, `tools` and `mcp_servers` keys, and what a phase's table replaces; `docs/how-it-works.md`'s allowlist row: per phase, plus `tools` and `mcp_servers`; mention `scripts/cost-report.py` and its usage line in the README.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] `factory config` check: with `FACTORY_HOME` in a temp dir and a temp git repository, run `factory init`, append `[building.agent]` with `model = "sonnet"`, `effort = "medium"`, `timeout_minutes = 90`, `tools = ["Read", "Bash"]`, `mcp_servers = []`; assert `factory config` prints `building agent:        sonnet, 90 minutes, effort medium, tools Read, Bash, mcp servers (none)` and `planning agent:        default model, 60 minutes`, and `factory config --json` has `phase_agents.building.mcp_servers == []` and `phase_agents.planning.mcp_servers == null`. Delete the temp dirs.
- [ ] Readiness check: in the same setup, set `[building.agent] mcp_servers = ["no-such-server"]` and `CLAUDE_CONFIG_DIR` to a temp dir with a `.claude.json` defining only `playwright`; assert `factory projects` (or the readiness the CLI shows) lists "MCP server `no-such-server` in `mcp_servers` under [building.agent] is not in Claude Code's MCP config; add it with `claude mcp add`, or remove it".
- [ ] Cost report check: build a fixture root `<tmp>/p/tasks/t/logs/agents/` with a building log whose first line is a `factory_session` record with model `sonnet` and a `result` with `total_cost_usd` 3, a second building log `-2` with no record, an assistant message of model `claude-opus-5-5` and a `result` with `total_cost_usd` 1; run `scripts/cost-report.py --root <tmp>` and assert the building row of "Per phase" shows 2 sessions and "sonnet 75% · claude-opus-5-5 25%" in the "Models" column.
