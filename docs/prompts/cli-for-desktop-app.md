# Prompt: make the CLI usable by the desktop app

Paste this into a fresh session at the repository root.

---

The desktop app (`apps/desktop`) is going to read and write factory state by calling the `factory` binary with `--json`, instead of linking `factory-core`. The app does not run inside a repository and shows several projects at once, so the CLI needs four additions. Make them in `crates/factory-core` and `crates/factory-cli`, following the `rust-architect` skill and the existing shape of the commands (one thin command per verb, a view in `factory-core/src/views`, tests next to each command).

Do not touch `apps/desktop` or the agent skills. Do not start agents from anything here.

## 1. `factory projects`

List every project the factory is set up for (each folder under `~/.factory/` with a config).

- Works from any directory, also outside a repository.
- Output: the existing `ProjectView` (`name`, `repository`), as a list. Plain text: one line per project.
- The core already has it: `wiring::project_finder()`.

## 2. A global `--project <name>` flag

Today every command finds its project from the current directory (`Services::open(cwd)`). Keep that as the default.

- `--project <name>` (global, optional) picks the project by its name under `~/.factory/` and wins over the current directory.
- With it, every command works from any directory: the services are opened for that project's `repository`.
- An unknown name fails with a message that names it and points to `factory projects`.
- Outside a repository and without `--project`, the error says to pass `--project` or `cd` into a repository.
- `factory init` ignores the flag (it sets up the repository you are in); say so in its help.

## 3. `factory list --all`

List the tasks of every project in one call.

- Combines with `--waiting`.
- JSON: a list of projects, each `{ name, repository, tasks: [TaskView], error }`, where `error` is set when that project's tasks could not be read and the other projects are still listed. This is the shape `apps/desktop/src-tauri/src/commands/board.rs` builds today (`ProjectBoardView`); move that into a core view.
- Plain text: the usual list, under a heading per project.
- `--all` and `--project` together is an error.

## 4. More in `list`

A card on the board is drawn from one `list` call, so each `TaskView` in `factory list` (with or without `--all`) must carry what today needs a `status`, `question list` and `finding list` per task:

- `agent_running`: filled in from the run lock (today only `status` does it; `list` always says `false`).
- `open_questions`: how many questions wait for a human.
- `findings_awaiting_decision`: how many findings are `needs-decision`.

Keep `list` free of anything slow: no `gh`, no `git`, no checks. Only task files and locks.

The plain text of `list` may stay as it is, except that a task whose agent is running should say so.

## Also

- Move the history read model (`HistoryEntryView`, `HistoryView`) from `crates/factory-cli/src/cli/history.rs` to `factory-core/src/views`. No change in output.
- Every error with `--json` keeps the shape `{ "error": "<message>" }` and a non-zero exit code, for the new commands and flags too.
- Update `README.md` (commands table, a line on `--project`) and the two lines of `docs/desktop-app.md` that say the app links the library and does not shell out: it now calls the binary. Leave the rest of that document alone.

## Done when

- `cargo build`, `cargo test` and `cargo clippy -- -D warnings` pass at the workspace root.
- From `/tmp`, with two projects set up: `factory projects --json` lists both; `factory list --all --waiting --json` returns both with their tasks; `factory --project <name> status <task> --json` and `factory --project <name> add "…"` work.
- Inside a repository, every existing command behaves as before with no flag.
- Tests cover: an unknown project, `--all` with `--project`, no repository and no flag, a project whose tasks cannot be read, `agent_running` true while the run lock is held, and the two counts.

## Not in scope

- A server, or running agents on another machine.
- Changes to `factory run`. The app will call `factory --project <name> run <task>` after each human verb, as a background process, so `run` only has to work with `--project` like every other command.
- Notifications, archiving closed tasks, pull request or CI state.

---

## Follow-up: error codes in `--json`

Found while building the screens. With `--json`, a refusal is only `{ "error": "<message>" }`, and the messages speak to someone at a terminal ("pass --force", "drop the task with `factory cancel …`"). The app needs to tell some refusals apart, to say them in its own words or to react to them.

- Add a stable `code` next to the message: `{ "error": "<message>", "code": "<kebab-case>" }`, one per `TaskError` variant (`work-would-be-lost`, `pull-request-not-merged`, `already-exists`, `illegal-move`, `not-blocked`, `already-running`, …). The message does not change.
- The app uses three today: `work-would-be-lost` (the cancel dialog then offers to discard), `pull-request-not-merged` ("not merged yet" is an answer, not an error) and `already-exists` (the new task form).
- `apps/desktop/src/api/factory.ts` has the type the front end expects (`RefusalCode`).
