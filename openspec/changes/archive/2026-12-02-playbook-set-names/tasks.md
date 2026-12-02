# Tasks

## 1. Walking skeleton

- [x] 1.1 No new types or signatures. Make `FilePlaybookRepository::write` (test support) create the playbook file's parent folder instead of only the playbooks directory, so tests can seed `<set>/<name>.md`. Done when `scripts/run-tests.sh --rust` passes.

## 2. Behaviour (TDD)

- [x] 2.1 `playbook_name::it_should_accept_a_set_and_a_name` — `typescript/build`, `shared/publish`, `rust2/pr-v2` and a 50-char set with a 50-char name are accepted.
- [x] 2.2 `playbook_name::it_should_fail_if_name_is_not_kebab_case` (update) — today's rejected values give "playbook name must be <name> or <set>/<name>, each part kebab-case, starting with a letter and at most 50 characters: '<name>'".
- [x] 2.3 `playbook_name::it_should_fail_if_a_set_name_could_leave_the_playbooks_dir` — `a/b/c`, `../x`, `/x`, `x/`, `x//y`, `X/y`, `x/.y`, `x/..`, `./x` and a 51-char part after `/` are refused with the new message.
- [x] 2.4 `readiness_checker::it_should_list_a_missing_set_playbook_with_its_expected_file` — missing `typescript/build` makes the project not ready with "… create typescript/build.md in the playbooks directory …".
- [x] 2.5 `readiness_checker::it_should_list_an_invalid_playbook_name_with_the_rule` — `a/b/c` declared: `missing` has the new invalid-name message; the config still loads.
- [x] 2.6 `cli::status::it_should_show_a_set_playbook_by_its_path` — `playbook` is `<home>/playbooks/typescript/build.md` for a task in `building`.
- [x] 2.7 `task_runner::it_should_run_a_phase_with_set_playbooks` — every phase declared as `typescript/<phase>`: running a task in `building` is not refused and starts the building agent.
- [x] 2.8 `http::tests::it_should_create_the_factory_home_when_it_starts` — the server creates a missing factory home when it starts, and no `playbooks` folder in it.

## 3. Infrastructure adapters (TDD)

FilePlaybookRepository:

- [x] 3.1 `it_should_find_a_playbook_in_a_set_folder` — `typescript/build.md` found with its phase and path.
- [x] 3.2 `it_should_find_what_was_written_in_a_set` — `write` of `shared/publish` then `find` returns it.
- [x] 3.3 `it_should_find_a_playbook_through_symlinked_directories` — playbooks dir and `typescript/` both symlinks to directories; `find` returns `<playbooks>/typescript/build.md`.
- [x] 3.4 `it_should_not_read_files_next_to_a_playbook` — an unusable `typescript/references/conventions.md` does not affect finding `typescript/build`.

TomlConfigRepository:

- [x] 3.5 `it_should_hint_both_playbook_name_forms` — the `init` config hint names `<name>` (`~/.factory/playbooks/<name>.md`) and `<set>/<name>` (`~/.factory/playbooks/<set>/<name>.md`).

## 4. Verification

- [x] 4.1 Docs: docs/playbooks.md ("A name resolves to…" with both forms; "Playbooks come in sets": a set is a folder, `shared/` holds what several sets use; a short section on references: relative to the playbook's own file, read by the agent on demand, never listed or validated by the factory; rule 7: a playbook does not depend on installed skills and may read files of the library). README.md: Configuration example with `typescript/plan` … `shared/publish`, "Where things live", install by linking the whole playbooks directory. playbooks/README.md: same install step; do not move or rewrite the four playbooks.
- [x] 4.2 `scripts/run-tests.sh --lint --rust --web`.
- [x] 4.3 Manual (agent): with FACTORY_HOME in a temp dir, `playbooks` a symlink to a temp library holding `typescript/{plan,build,audit}.md` and `shared/publish.md` (with matching `phase`), a temp git repo, `factory serve --listen 127.0.0.1:<free port>`, `factory init`, declare the four `typescript/*`/`shared/publish` names: `factory projects` shows the project ready; `factory add` + move a task to `building`, `factory status <task> --json` shows `playbook` = `<home>/playbooks/typescript/build.md`; delete `typescript/build.md`: `playbook_problem` and readiness name `typescript/build.md`; set `a/b/c`: the invalid-name message; set `rust-build` with `rust-build.md` present: resolves as before. Stop the server, delete the temp dirs.
- [x] 4.4 Manual (human): one real agent run with a set playbook that reads `references/conventions.md` by relative path, confirming the agent's `Read` permissions reach it.
- [x] 4.5 Docs: README.md server steps run `ln -s <library> ~/.factory/playbooks` after `scripts/update-factory.sh` (the started server created `~/.factory`); playbooks/README.md says the factory home exists once the server has started; docs/todo.md:39 says the library is linked, not copied.
- [x] 4.6 `scripts/run-tests.sh --lint --rust --web`.
- [x] 4.7 Manual (agent): `FACTORY_HOME` a temp path that does not exist, `factory serve --listen 127.0.0.1:<free port>`: the home exists and has no `playbooks`; `ln -s <temp library> $FACTORY_HOME/playbooks` succeeds. Stop the server, delete the temp dirs.
