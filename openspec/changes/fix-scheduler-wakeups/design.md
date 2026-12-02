# Design

## Review
- Decision (user): timed pass interval is a `server.toml` key `[server] pass_interval_secs`, default 10, not a fixed constant; 0 and anything over 3600 refused at start like `max_agents = 0`.
- Decision (user, after audit): default lowered from 60 to 10 (a pass reads the board once, as a board page load does) and capped at 3600: a longer wait has no use, and the cap keeps `tokio::time::timeout`'s deadline far from overflowing (an interval near `i64::MAX` seconds panicked the pass loop).
- Decision (user): runs started by name keep taking a place among `max_agents` (jump the queue, not an extra place); only specs/docs change, no code.
- Timed pass lives in the server's pass loop (wait for a wake-up or the interval, whichever comes first), not a file watcher on `*.run.lock`; the scheduler itself is unchanged.
- `server-stopping` mapped to 503 explicitly, not left to the default 409: the refusal is temporary, not a conflict with the task's state.
- The "still paused" note is computed by the CLI from the view it got back (`paused` true and `--project` named), printed by `main` on stderr only without `--json`; no new API field.
- New/changed public items: `SERVER_STOPPING` code; `ServerConfig::pass_interval_secs`; `cli::scheduler::still_paused_note`.
- API/CLI/stored-file changes: new error code + 503; `scheduler status --project` filters `paused_projects`; stderr note; `run` help text; optional `server.toml` key (missing = 60).
- Out of scope: retrying tasks with a recorded problem on the timer (they still wait for a change, `run` or `resume`).
- Risk: each timed pass reads every project's tasks; cheap at the lab's scale.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures
```rust
// crates/factory-core/src/domain/shared/errors.rs
/// A refusal of a server that is stopping: try again once it is back.
pub const SERVER_STOPPING: &str = "server-stopping";
```
```rust
// crates/factory-server/src/server_config.rs
pub struct ServerConfig {
    pub max_agents: usize,
    /// Seconds between two timed passes of the scheduler.
    pub pass_interval_secs: u64,
    pub allowed_origins: Vec<String>,
    pub allowed_hosts: Vec<String>,
}
```
```rust
// crates/factory-server/src/server.rs
async fn schedule(scheduler: Scheduler, interval: Duration);
```
```rust
// crates/factory-cli/src/cli/scheduler.rs
/// The note for a resume of the project named with `--project` that
/// leaves it paused because every project is.
pub fn still_paused_note(client: &Client, view: &SchedulerView) -> Option<String>;
```

## Call Stack
- Timed pass: `server::launch(config)` → `schedule(scheduler, Duration::from_secs(config.pass_interval_secs))` → loop { `spawn_blocking(scheduler.schedule())`; `select!(scheduler.woken(), sleep(interval))` }.
- Stopping refusal: `POST …/run` → `Scheduler::run` → `reserve` → `ApiError::new(SERVER_STOPPING, STOPPING)` → `HttpError::from` → 503.
- Status filter: `cli::scheduler::status(client)` → `client.scheduler(Status)` → keep `running`, `queue`, `paused_projects` of `client.named_project()`.
- Note: `main::execute` → `run::resume(client)` / `scheduler::resume(client)` → `view`; if `!json` and `scheduler::still_paused_note(&client, &view)` is `Some(note)` → `eprintln!(note)`; then `show(json, &view)`.

## Test Plan
1. Behaviour tests
   1. `it_should_start_a_task_another_process_released_on_the_next_timed_pass` (server, `http/tests.rs`, next to the other tests that start a real server): run lock held while the server starts with `pass_interval_secs = 1`, then released with no event; the agent is started within a few seconds.
   2. `it_should_keep_a_task_waiting_while_a_run_asked_for_holds_the_only_place` (scheduler): `max_agents` 1, `run c-asked`, pass → `a-first` queued; after `c-asked` ends, a pass starts `a-first` (regression test pinning the documented behaviour; expected to pass at once).
   3. `it_should_start_nothing_once_it_is_stopped` (scheduler, existing): expectation changes to `server-stopping`.
   4. `it_should_answer_every_code_with_the_status_it_stands_for` (http error, existing): adds `("server-stopping", 503)`.
   5. `it_should_show_only_the_pauses_of_the_project_named` (cli scheduler): `api` paused by name, `status --project repository` → `paused_projects` empty.
   6. `it_should_note_that_the_project_named_stays_paused_while_everything_is` (cli scheduler): everything paused, resume `--project repository` → note naming `repository`.
   7. `it_should_note_nothing_when_the_project_named_runs_again` (cli scheduler): only `repository` paused, resume it → `None`; same with no `--project`.
2. Infrastructure tests (server config file)
   1. `it_should_pass_every_ten_seconds_by_default` (server_config): file without the key → `pass_interval_secs` 10.
   2. `it_should_read_the_pass_interval` (server_config): `pass_interval_secs = 30` read.
   3. `it_should_refuse_a_pass_interval_of_zero` (server_config): `pass_interval_secs = 0` → the spec's message.
   4. `it_should_refuse_a_pass_interval_over_an_hour` (server_config): `pass_interval_secs = 3601` → the spec's message.
   5. `it_should_read_a_pass_interval_of_an_hour` (server_config): `pass_interval_secs = 3600` read.
