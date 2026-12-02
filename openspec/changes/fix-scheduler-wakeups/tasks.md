# Tasks

## 1. Walking skeleton

- [x] 1.1 Add `SERVER_STOPPING` in `factory-core` errors, `ServerConfig::pass_interval_secs` (default 60, not yet validated; later lowered to 10, see 3.4), `schedule(scheduler, interval)` in `server.rs` taking the interval from the config but still waiting only on `woken()`, `cli::scheduler::still_paused_note` returning `None`, and `main` printing its note on stderr without `--json` after `run` (no task) and `scheduler resume`; update `ServerConfig` literals in tests. Verify: workspace builds and `scripts/run-tests.sh --rust` passes, no new tests; commit.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_start_a_task_another_process_released_on_the_next_timed_pass`: the pass loop also passes every `pass_interval_secs`. Update the "When passes are made" lines of `docs/server.md` and `docs/how-it-works.md`. Verify: test red then green; commit.
- [x] 2.2 `it_should_keep_a_task_waiting_while_a_run_asked_for_holds_the_only_place`: pins that a run by name takes a place (expected green at once: keep as regression test). Say it in `docs/server.md` and `docs/how-it-works.md` ("jumps the queue, takes a place"), and in `ServerConfig::max_agents`'s doc comment. Verify: test passes; commit.
- [x] 2.3 `it_should_start_nothing_once_it_is_stopped` now expects `server-stopping`: `reserve` refuses with the new code. Add `server-stopping` to the README's error codes. Verify: red then green; commit.
- [x] 2.4 `it_should_answer_every_code_with_the_status_it_stands_for` with `("server-stopping", 503)`: map it in `http/error.rs` and its doc comment; mention 503 in `docs/server.md`'s errors paragraph. Verify: red then green; commit.
- [x] 2.5 `it_should_show_only_the_pauses_of_the_project_named`: `scheduler status --project` filters `paused_projects`; fix the function's doc comment. Verify: red then green; commit.
- [x] 2.6 `it_should_note_that_the_project_named_stays_paused_while_everything_is`: `still_paused_note` returns the spec's note. Fix the `run` help text in `cli/mod.rs` (only the named project is resumed with `--project`). Verify: red then green; commit.
- [x] 2.7 `it_should_note_nothing_when_the_project_named_runs_again`: no note when the project runs again or no project is named. Verify: test passes (keep as regression if green at once); commit.

## 3. Infrastructure adapters (TDD)

- [x] 3.1 `it_should_pass_every_ten_seconds_by_default` (server config file). Verify: red/regression then green; commit.
- [x] 3.2 `it_should_read_the_pass_interval` (server config file). Verify: red/regression then green; commit.
- [x] 3.3 `it_should_refuse_a_pass_interval_of_zero` (server config file): refuse with "`pass_interval_secs` is 0 in <path>: the scheduler would pass over the queue without pause; give it at least 1". Document the key in the README's `server.toml` section and `docs/server.md`. Verify: red then green; commit.
- [x] 3.4 `it_should_refuse_a_pass_interval_over_an_hour` and `it_should_read_a_pass_interval_of_an_hour` (server config file): cap at 3600 and lower the default to 10, from the audit. Update README, `docs/server.md`, `docs/how-it-works.md`. Verify: red then green; commit.

## 4. Verification

- [x] 4.1 Run `scripts/run-tests.sh --lint --rust --web --web-ui` and verify everything passes.
- [x] 4.2 Manual (agent): with `FACTORY_HOME` in a temporary directory and `server.toml` `pass_interval_secs = 2`, start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_SERVER` pointing at it; verify `factory scheduler pause`, then `factory --project <p> run` prints the view with `scheduler:  paused` and the note on stderr, the same with `--json` prints nothing on stderr; `factory --project <p> scheduler status --json` lists only `<p>` in `paused_projects`; `pass_interval_secs = 0` makes `serve` fail with the spec's message. Stop the server and delete the temporary home.
- [ ] 4.3 Manual (human): on the lab, after `scripts/update-factory.sh`, confirm the service starts with no `pass_interval_secs` in `~/.factory/server.toml` and tasks keep being picked up.
