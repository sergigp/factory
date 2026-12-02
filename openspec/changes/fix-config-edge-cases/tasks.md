# Tasks

## 1. Walking skeleton

- [x] 1.1 Add `indexmap` (serde) and `toml`'s `preserve_order`; switch `PhaseConfig.checks` and `ConfigView.*_checks` to `IndexMap`; add `AgentConfig::check_timeout` (returns `Ok(())`), `factory_config::program` (returns the first word, as today), `FactoryPaths::session_log` (returns `<stem>.jsonl`) and make `FactoryPaths::with_worktrees_dir` return `anyhow::Result<Self>` (same mapping, `Ok`); add `TomlConfigRepository::ensure_not_playbooks` (returns `Ok(())`) called from `find`; route `TaskRunner::log_for` through `session_log` and call `check_timeout` from `ensure_ready`. Workspace builds, all existing tests pass.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_run_declared_checks_in_the_order_they_are_written`: the gate runs and shows declared checks in written order.
- [x] 2.2 `it_should_list_checks_in_the_order_they_are_written`: the `config` query keeps written order in `*_checks`.
- [x] 2.3 `it_should_allow_the_program_after_a_negation`: `! grep …` allows `Bash(grep *)`.
- [x] 2.4 `it_should_allow_the_program_after_variable_assignments`: `RUST_LOG=debug FOO=1 cargo test` allows `Bash(cargo *)`.
- [x] 2.5 `it_should_allow_no_tool_for_a_command_without_a_program`: `FOO=1` and `!` add no tool.
- [x] 2.6 `it_should_refuse_to_run_with_a_zero_timeout`: `not-ready-to-run` with "`timeout_minutes` under [agent] must be at least 1", no agent started, task unchanged.
- [x] 2.7 `it_should_log_a_session_to_its_own_file_when_one_started_in_the_same_second`: a taken log name gives `<ts>-<phase>-2.jsonl`.
- [x] 2.8 `it_should_refuse_a_repository_named_playbooks`: `init` in a repository named `playbooks` fails with the reserved-name message and writes nothing.
- [x] 2.9 `it_should_refuse_a_worktrees_dir_in_another_users_home`: `~bob/trees` makes opening the project fail with the worktrees_dir message.

- [x] 2.10 `it_should_allow_the_program_after_a_quoted_variable_value`: split commands with `shlex` (add the dependency).
- [x] 2.11 `it_should_allow_no_tool_for_a_negation_out_of_place`: skip only one leading `!`; a `!` left as the program adds no tool.
- [x] 2.12 `it_should_split_on_whitespace_a_command_whose_quotes_do_not_balance`.
- [x] 2.13 `it_should_list_logs_in_the_order_their_sessions_started`: numbered logs after the unnumbered one, in numeric order.
- [x] 2.14 `should read the phase of a numbered session log` (desktop).
- [x] 2.15 Reserved-name message: drop "or set FACTORY_HOME" (code and the tests that pin the message); the `playbooks` init test compares the whole directory listing, not a count.

## 3. Infrastructure adapters (TDD)

- [x] 3.1 Factory paths: `it_should_put_worktrees_in_the_home_directory_for_a_bare_tilde`.
- [x] 3.2 Factory paths: `it_should_number_session_logs_whose_name_is_taken` (`-3` when `<stem>` and `-2` exist).
- [x] 3.3 TOML config repository: `it_should_read_inline_table_checks_in_the_order_written`.

## 4. Verification

- [x] 4.1 Docs: README configuration section (playbook comment: a run refuses while the task's phase or any later one has no playbook; `worktrees_dir` comment: `~`, and that a relative dir puts worktrees inside the repository; checks run in written order) and `init`'s config comment (`PLAYBOOKS_HINT`), updating the test that pins the written config; update the `create_log` comment that says sessions share a log.
- [x] 4.2 Run `scripts/run-tests.sh --lint --rust --web`; all pass.
- [x] 4.4 Run `scripts/run-tests.sh --lint --rust --web --web-ui` after 2.10–2.15; all pass.
- [x] 4.3 Manual (agent): with `FACTORY_HOME` in a temp dir and a temp git repo, start `factory serve --listen 127.0.0.1:<free port>`; `factory init`, write a config with `[building.checks]` `zeta` then `alpha` = `! true` / `FOO=1 true`, `timeout_minutes = 0`; check `factory config` lists `zeta` before `alpha` and allowed tools include `Bash(true *)` and no `Bash(! *)`/`Bash(FOO=1 *)`; check `factory run <task>` fails with the timeout problem; set `worktrees_dir = "~bob/x"` and check commands fail with the worktrees_dir message; `factory init` in a repo dir named `playbooks` fails; stop the server and delete the temp home.
