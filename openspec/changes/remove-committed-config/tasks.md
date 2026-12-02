# Tasks

## 1. Walking skeleton

- [x] 1.1 Nothing to create: design.md adds no types or signatures. Confirm the workspace builds and the existing tests pass (`scripts/run-tests.sh --rust`).

## 2. Behaviour (TDD)

- [ ] 2.1 `it_should_initialise_a_repository_with_a_config_committed_in_it` — `init` creates the home config (`created: true`, `base_branch: "main"`) even though `.factory/config.toml` is committed. GREEN: `TomlConfigRepository::find` reads only the home config; remove `FactoryPaths::repository_config_file` and the test `it_should_prefer_a_config_committed_in_the_repository`, which pins the removed behaviour.
- [ ] 2.2 `it_should_list_a_project_initialised_beside_a_committed_config` — after that `init`, `projects` lists the project with its repository.
- [ ] 2.3 `it_should_show_the_project_home_config_over_a_committed_one` — `config` shows the home config's base branch, not the committed file's.
- [ ] 2.4 `it_should_fail_as_not_initialised_with_only_a_committed_config` — `config` fails with `not-initialised` when only the committed file exists.

## 3. Infrastructure adapters (TDD)

- [ ] 3.1 `TomlConfigRepository`: `it_should_not_read_a_config_committed_in_the_repository` — `find` returns `None` when only `.factory/config.toml` exists under the root.

## 4. Verification

- [ ] 4.1 Docs: remove the "commit `.factory/config.toml`" lines from `README.md` and `docs/implementation-notes.md`, and the doc comments mentioning it in `toml_config_repository.rs` and `factory_paths.rs`.
- [ ] 4.2 Run `scripts/run-tests.sh --lint --rust --web`; everything passes.
- [ ] 4.3 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory, in a git repository holding only `.factory/config.toml` (`base_branch = "trunk"`). Check that `factory init` replies `created: true` with base branch `main`, that `factory projects` lists the project, and that `factory --project <name> config` run from outside the repository shows `main`. Then stop the server and delete the temporary `FACTORY_HOME`.
