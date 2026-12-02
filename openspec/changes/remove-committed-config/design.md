# Design

## Review
- Remove the committed `.factory/config.toml` override instead of making `init` write a home config next to it (user decision: alpha, override is a leftover from 16bb42f).
- `TomlConfigRepository::find` reads only the project home's `config.toml`; `FactoryPaths::repository_config_file` is deleted. `FactoryInitialiser` is unchanged: once `find` stops seeing the committed file, `init` creates the home config on its own.
- One-repository-per-home check (`ensure_same_repository`) is kept as is.
- Public types/ports: none new; `FactoryPaths::repository_config_file` removed.
- HTTP API, CLI and stored-file formats: none changed. Behaviour changes only for repositories that hold a committed file.
- Out of scope: warning the user that a committed file is now ignored; migrating its settings automatically.
- Assumption: the existing `it_should_prefer_a_config_committed_in_the_repository` test pins the removed behaviour and is deleted in the GREEN step of cycle 1.
- Risk: someone relying on a committed file silently loses its settings. Accepted (alpha, single user); README/notes updated.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan

### 1. Behaviour (CLI over the in-process core, real TOML files in a `TestFactoryDir`)
1. `crates/factory-cli/src/cli/init.rs` — `it_should_initialise_a_repository_with_a_config_committed_in_it`: repository has `.factory/config.toml` with `base_branch = "trunk"` and no home config; `init` replies `created: true`, `base_branch: "main"`, `config_file` = home path; the home config equals `FactoryConfig::initial(root)`.
2. `crates/factory-cli/src/cli/projects.rs` — `it_should_list_a_project_initialised_beside_a_committed_config`: after `init` in that repository, `projects` lists it with its root. (Expected to pass once 1 is green: keep it as a regression test.)
3. `crates/factory-cli/src/cli/config.rs` — `it_should_show_the_project_home_config_over_a_committed_one`: home `base_branch = "main"`, committed `trunk`; `config` shows `main`.
4. `crates/factory-cli/src/cli/config.rs` — `it_should_fail_as_not_initialised_with_only_a_committed_config`: only the committed file exists; `config` fails with `not-initialised`.

### 2. Infrastructure: `TomlConfigRepository` (real files)
5. `it_should_not_read_a_config_committed_in_the_repository`: only `.factory/config.toml` exists under the root; `find` returns `None`.
