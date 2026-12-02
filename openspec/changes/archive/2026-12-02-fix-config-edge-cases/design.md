# Design

## Review
- Checks keep their written order with `IndexMap` (the `toml` crate reads tables in document order, so no `preserve_order` feature), not a `Vec` of `{name, command}` tables (that would change the config format).
- Zero timeout is refused by the run's readiness check, not when the config is read (reading it is what status, listing and `config` need).
- A same-second session gets `-2`, `-3`… picked by checking the files on disk; one run per task at a time makes check-then-create safe. The other option was sub-second timestamps, which would rename every log.
- `~user` in `worktrees_dir` is refused rather than looked up in the user database. A literal `~foo` folder is no longer possible.
- The `playbooks` guard sits with the same-repository guard in the config repository, so every command, `init` included, hits it.
- A check command is split with the `shlex` crate (falling back to whitespace when quotes don't balance), not a hand-written splitter; only one leading `!` is skipped.
- Same-second logs are put in session order where the `logs` query lists them (the log list view), not by renaming logs (`-2` sorts before `.jsonl`) or changing the generic file listing.
- Changed types: `PhaseConfig.checks`, `ConfigView.*_checks` (now `IndexMap`), `AgentConfig::check_timeout`, `FactoryPaths::with_worktrees_dir` (fallible), `FactoryPaths::session_log`. No new ports.
- HTTP/CLI/stored files: none, except the `logs` order of same-second sessions; `config` JSON keeps its shape, only the order of keys in `*_checks` changes.
- Out of scope: `sh -c …` checks still grant `Bash(sh *)`; refusing relative `worktrees_dir`; README/hint fix for the intended playbook rule is docs only.
- Assumptions: `serde_json` keeps the order when the CLI reads `ConfigView` into an `IndexMap` (it visits keys in stream order).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types touched
---
classDiagram
  class FactoryConfig {
    +checks_for(phase, slug) Vec~Check~
    +allowed_tools() Vec~String~
  }
  class PhaseConfig {
    +checks: IndexMap~String,String~
  }
  class AgentConfig {
    +timeout_minutes: u64
    +check_timeout() Result
  }
  class ConfigView {
    +*_checks: IndexMap~String,String~
  }
  class FactoryPaths {
    +with_worktrees_dir(configured) Result~Self~
    +session_log(slug, stem) PathBuf
  }
  class TomlConfigRepository {
    +find() Result~Option~FactoryConfig~~
  }
  class TaskRunner
  FactoryConfig *-- PhaseConfig
  FactoryConfig *-- AgentConfig
  ConfigView ..> FactoryConfig
  TaskRunner ..> FactoryConfig
  TaskRunner ..> FactoryPaths
  TomlConfigRepository ..> FactoryPaths
  class PhaseConfig:::changed
  class AgentConfig:::changed
  class ConfigView:::changed
  class FactoryPaths:::changed
  class TomlConfigRepository:::changed
  class TaskRunner:::changed
  class FactoryConfig:::changed
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

```mermaid
---
title: factory run (readiness and log)
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant TR as TaskRunner
    participant AC as AgentConfig
    participant FP as FactoryPaths
  end
  box Unchanged
    participant CR as ConfigRepository
    participant AR as AgentRunner
  end
  TR->>AR: check()
  TR->>CR: find()
  TR->>AC: check_timeout()
  alt timeout_minutes == 0
    AC-->>TR: Err("`timeout_minutes` under [agent] must be at least 1")
    TR-->>TR: NotReadyToRun (with other problems)
  end
  TR->>FP: session_log(slug, "<ts>-<phase>")
  FP-->>TR: first free of <stem>.jsonl, <stem>-2.jsonl, …
  TR->>AR: run(session)
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/config/phase_config.rs
#[serde(default, skip_serializing_if = "IndexMap::is_empty")]
pub checks: IndexMap<String, String>,
```

```rust
// crates/factory-core/src/views/config_view.rs
pub planning_checks: IndexMap<String, String>,
pub building_checks: IndexMap<String, String>,
pub verification_checks: IndexMap<String, String>,
pub publishing_checks: IndexMap<String, String>,
```

```rust
// crates/factory-core/src/domain/config/agent_config.rs
impl AgentConfig {
    /// Fails when no agent could run: a zero timeout stops it at once.
    pub fn check_timeout(&self) -> anyhow::Result<()>;
}
```

```rust
// crates/factory-core/src/domain/config/factory_config.rs
/// The program a check command runs: its first word after a leading `!`
/// and any `NAME=value` words, split as the shell splits them.
fn program(command: &str) -> Option<String>;
/// The command's words by `shlex`, or on whitespace when quotes do not balance.
fn shell_words(command: &str) -> Vec<String>;
```

```rust
// crates/factory-core/src/views/log_view.rs
/// Where a log's session comes among the task's: `<stem>.jsonl` is the
/// first of its second, `<stem>-<n>.jsonl` the n-th.
fn session_order(name: &str) -> (&str, u32);
```

```typescript
// apps/desktop/src/api/http-factory.ts
const LOG_NAME = /^(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})Z-(.+?)(?:-\d+)?\.jsonl$/;
```

```rust
// crates/factory-core/src/infrastructure/shared/factory_paths.rs
impl FactoryPaths {
    pub fn with_worktrees_dir(self, configured: &str) -> anyhow::Result<Self>;
    /// `<logs dir>/<stem>.jsonl`, or `<stem>-<n>.jsonl` for the lowest free n from 2.
    pub fn session_log(&self, slug: &TaskSlug, stem: &str) -> PathBuf;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/toml_config_repository.rs
impl TomlConfigRepository {
    fn ensure_not_playbooks(&self) -> anyhow::Result<()>;
}
```

Dependencies: `indexmap` with `serde` (workspace), `shlex`.

## Call Stack

- `factory run` → `TaskRunner::run` → `ensure_ready(task)` → `[agents.check(), configs.find()?.agent.check_timeout(), pull_requests.check()]` + `missing_playbooks(phase)` → `NotReadyToRun`.
- `TaskRunner::session_for` → `log_for(task)` → `paths.session_log(slug, "<ts>-<phase>")`.
- `Services::open` → `locate(paths)` → `TomlConfigRepository::find` → `ensure_not_playbooks` → `ensure_same_repository` → `paths.with_worktrees_dir(configured)?`.
- `FactoryConfig::allowed_tools` → `program(command)` per declared command → `Bash(<program> *)`.

## Test Plan

Behaviour tests:
1. `it_should_run_declared_checks_in_the_order_they_are_written` (api, gate): `zeta` then `alpha` in `[building.checks]` → gate shows `zeta` before `alpha`.
2. `it_should_list_checks_in_the_order_they_are_written` (api, `config` query): `building_checks` keys are `zeta`, `alpha`.
3. `it_should_allow_the_program_after_a_negation` (FactoryConfig): `! grep -r TODO src` → `Bash(grep *)`, no `Bash(! *)`.
4. `it_should_allow_the_program_after_variable_assignments` (FactoryConfig): `RUST_LOG=debug FOO=1 cargo test` → `Bash(cargo *)`.
5. `it_should_allow_no_tool_for_a_command_without_a_program` (FactoryConfig): `FOO=1` and `!` add nothing.
6. `it_should_refuse_to_run_with_a_zero_timeout` (TaskRunner): `not-ready-to-run` with the timeout problem, no session started, task unchanged.
7. `it_should_log_a_session_to_its_own_file_when_one_started_in_the_same_second` (TaskRunner): with `<ts>-building.jsonl` already there, the session's log is `<ts>-building-2.jsonl`.
8. `it_should_refuse_a_repository_named_playbooks` (api `init`): fails with the reserved-name message, nothing written under the home.
9. `it_should_refuse_a_worktrees_dir_in_another_users_home` (wiring `Services::open`): `~bob/trees` fails with the worktrees_dir message.

13. `it_should_allow_the_program_after_a_quoted_variable_value` (CLI `config`): `RUSTFLAGS="-D warnings" cargo clippy` → `Bash(cargo *)`.
14. `it_should_allow_no_tool_for_a_negation_out_of_place` (FactoryConfig): `! ! x` and `FOO=1 ! x` add no tool.
15. `it_should_split_on_whitespace_a_command_whose_quotes_do_not_balance` (FactoryConfig): `FOO="a cmd` → `Bash(cmd *)`.
16. `it_should_list_logs_in_the_order_their_sessions_started` (CLI `logs`): `-10`, `-2` and the unnumbered log of one second list as unnumbered, `-2`, `-10`.
17. `should read the phase of a numbered session log` (desktop http-factory): `…Z-building-2.jsonl` is a Building session.

Infrastructure tests:
- factory paths
  10. `it_should_put_worktrees_in_the_home_directory_for_a_bare_tilde`: `~` → `$HOME/<slug>`.
  11. `it_should_number_session_logs_whose_name_is_taken`: with `<stem>.jsonl` and `<stem>-2.jsonl` present → `<stem>-3.jsonl`.
- toml config repository
  12. `it_should_read_inline_table_checks_in_the_order_written`: `checks = { zeta = "…", alpha = "…" }` reads as `zeta`, `alpha`.
