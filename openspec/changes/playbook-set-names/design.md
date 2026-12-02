## Review

- Decision (user): an invalid name is refused when the phase's playbook is looked up (readiness `missing`, status `playbook_problem`, runs), not when the config is parsed; the config still loads, as project-setup's "Playbook names … SHALL NOT be validated on read" says.
- Length: at most 50 characters per part, not 50 for the whole name, so a set prefix does not eat a name's budget (whole name ≤ 101). The message states it: "playbook name must be <name> or <set>/<name>, each part kebab-case, starting with a letter and at most 50 characters: '<name>'".
- `PlaybookName` splits on `/` into one or two parts and checks each with today's kebab-case rule, not `Path` normalisation: no part can be `.`, `..` or empty, so no containment check is needed.
- Resolution stays `dir.join(format!("{name}.md"))`: the OS follows symlinked directories, no `canonicalize` (it would change the `playbook` path shown in status).
- Frontmatter `name`: the factory never reads it (`parse` reads only `phase` and `description`), so it is left alone, not compared with the last part.
- `factory serve` creates the factory home at start (`create_dir_all` of `api.home()` in `server::launch`, once the `Api` is built, before serving), not left to a `mkdir` in the docs; never the playbooks dir (a real dir would catch the documented `ln -s` inside it).
- No new or changed public types or ports; `FilePlaybookRepository::write` (test support) creates the set folder.
- HTTP API, CLI and stored files: none; only the `invalid-input` text, the `factory init` config hint and `factory serve` creating the home change. `playbook-not-found` already prints `<name>.md`, so it names `typescript/build.md` with no code change.
- Out of scope: a set-level config key, scanning or validating `references/`, moving `playbooks/`, the phase skills (none says a playbook has no companions), the desktop (shows no playbook name), old installs whose `~/.factory/playbooks` is a real folder (alpha).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan

Behaviour tests:

1. `playbook_name::it_should_accept_a_set_and_a_name` — `typescript/build`, `shared/publish`, `rust2/pr-v2` and a 50-char set with a 50-char name are accepted, `as_str` unchanged.
2. `playbook_name::it_should_fail_if_name_is_not_kebab_case` (updated) — today's rejected values give the new message.
3. `playbook_name::it_should_fail_if_a_set_name_could_leave_the_playbooks_dir` — `a/b/c`, `../x`, `/x`, `x/`, `x//y`, `X/y`, `x/.y`, `x/..`, `./x`, a 51-char part after `/` are refused with the new message.
4. `readiness_checker::it_should_list_a_missing_set_playbook_with_its_expected_file` — `[building] playbook = "typescript/build"` with no file: not ready, `missing` has "playbook 'typescript/build' not found; create typescript/build.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)".
5. `readiness_checker::it_should_list_an_invalid_playbook_name_with_the_rule` — `[verification] playbook = "a/b/c"`: `missing` has the new invalid-name message; the config still loads.
6. `cli::status::it_should_show_a_set_playbook_by_its_path` — task in `building`, `typescript/build` declared and present: `playbook` is `<home>/playbooks/typescript/build.md`, no `playbook_problem`.
7. `task_runner::it_should_run_a_phase_with_set_playbooks` — every phase declared as `typescript/<phase>` with its files present: running a task in `building` is not refused and starts the building agent (the agent gets the path from status, test 6).
8. `http::tests::it_should_create_the_factory_home_when_it_starts` — the server started over a `TestFactoryDir` whose home does not exist yet: the home exists, `<home>/playbooks` does not.

Infrastructure tests (FilePlaybookRepository, real files):

9. `it_should_find_a_playbook_in_a_set_folder` — `typescript/build.md` found with its phase and path.
10. `it_should_find_what_was_written_in_a_set` — `write` of `shared/publish` creates `shared/` and `find` returns it.
11. `it_should_find_a_playbook_through_symlinked_directories` — playbooks dir is a symlink to a temp dir whose `typescript` is a symlink to another dir: `find` returns `<playbooks>/typescript/build.md`.
12. `it_should_not_read_files_next_to_a_playbook` — an unreadable/frontmatter-less `typescript/references/conventions.md` does not affect finding `typescript/build`.

Infrastructure tests (TomlConfigRepository):

13. `it_should_hint_both_playbook_name_forms` — the config `init` writes has a hint naming `<name>` and `<set>/<name>` and where each resolves.
