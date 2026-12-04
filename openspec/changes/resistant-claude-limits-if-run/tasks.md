# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies (no `todo!()`/`unimplemented!()`/`throw`): `AgentExit::UsageLimited` with its `Display` texts and every exhaustive match updated; `with_usage_limit` and `usage_limit_reset` in `claude_agent_runner.rs` (return `exit` and `None`), called from `run`; `ends_run` in `task_runner.rs` (returns `false`); `Pauses.usage_limit_resets_at` with its serde attributes and `waiting_for_usage_limit` (returns `self`), `waits_for_usage_limit` (`false`), `usage_limit_wait` (`None`), `USAGE_LIMIT_RETRY_MINUTES`; `Scheduler::new` taking `clock: Arc<dyn Clock>` (server passes `SystemClock`, every test helper passes `FixedClock`), `Inner.clock`, `wait_for_usage_limit` (does nothing), called from `RunEvents::phase_ended` for `UsageLimited`; `SchedulerView.usage_limit_resets_at` filled `None` everywhere a view is built (fixtures updated); TS `SchedulerStatus.usage_limit_resets_at` (HTTP passes it through, fake factory answers `null`, fixtures updated), `Need` `"limited"` (never derived yet, `needStatus`/`schedulerLine` switches made exhaustive), `QueueEntry.usage_limit_resets_at` filled by `queueEntry`, `needStatus` taking `now`; the e2e fake agent's `usage-limit` behaviour printing the three stream-json lines and exiting 1. Done when `cargo build` and `scripts/run-tests.sh --lint --rust --web` pass with no new tests.

## Behaviour

- [ ] `it_should_leave_the_task_as_it_was_if_the_agent_hit_the_usage_limit` (`task_runner.rs`): a limited session that left nothing is not a stall, counts no round, and the run ends after it.
- [ ] `it_should_log_that_the_agent_hit_the_usage_limit` (`task_runner.rs`): `session-ended` says "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z".
- [ ] `it_should_say_the_agent_hit_the_usage_limit` (`agent_exit.rs`): both `UsageLimited` texts.
- [ ] `it_should_end_the_run_if_the_agent_hit_the_usage_limit_after_reporting` (`task_runner.rs`): a reported `done` is acted on, then no next-phase agent starts.
- [ ] `it_should_start_no_agent_until_the_usage_limit_resets` (`scheduler/tests.rs`): the limit starts the wait; queued tasks are not started; status shows `usage_limit_resets_at`.
- [ ] `it_should_keep_the_later_usage_limit_wait` (`pauses.rs`): a wait ending earlier does not shorten one ending later.
- [ ] `it_should_wait_fifteen_minutes_if_the_usage_limit_gives_no_reset_time` (`scheduler/tests.rs`): no reset time waits clock + 15 min.
- [ ] `it_should_keep_waiting_for_the_usage_limit_after_a_restart` (`scheduler/tests.rs`): the wait is saved and restored.
- [ ] `it_should_start_agents_again_once_the_usage_limit_resets` (`scheduler/tests.rs`): a past wait holds nothing and the status shows null.
- [ ] `it_should_keep_waiting_if_the_usage_limit_wait_cannot_be_saved` (`scheduler/tests.rs`): an unsaved wait still holds.
- [ ] `it_should_run_a_task_by_name_while_waiting_for_the_usage_limit` (`scheduler/tests.rs`): `run` bypasses the wait.
- [ ] `it_should_stop_waiting_for_the_usage_limit_on_resume` (`scheduler/tests.rs`): resuming everything ends and unsaves the wait.
- [ ] `it_should_not_start_the_next_phase_while_waiting_for_the_usage_limit` (`scheduler/tests.rs`): a queue run ends before its next phase's agent while the wait holds.
- [ ] `it_should_say_until_when_the_scheduler_waits_for_the_usage_limit` (`scheduler_view.rs`): the `limit:` line of the scheduler text.
- [ ] `it("should say a task waits for the usage limit to reset")` (`task-text.test.ts`): need `limited` and its status line, not waiting on you.
- [ ] `it("should say a paused task waits for the scheduler while the usage limit holds")` (`task-text.test.ts`): paused wins over limited.
- [ ] `it("should say in the scheduler line that the task waits for the usage limit")` (`task-text.test.ts`): the Logs tab's line.

## Adapters

ClaudeAgentRunner:
- [ ] `it_should_say_the_agent_hit_the_usage_limit_with_its_reset_time`: real-log fixture lines → `UsageLimited(Some(2026-12-04T19:30:00Z))`.
- [ ] `it_should_say_the_agent_hit_the_usage_limit_without_a_reset_time`: only the `result` line and a non-JSON line → `UsageLimited(None)`.
- [ ] `it_should_say_the_agent_failed_if_its_error_is_not_the_usage_limit`: `overloaded_error` → `Failed(Some(1))`.
- [ ] `it_should_say_the_agent_ended_if_its_rate_limit_was_allowed`: allowed event and successful result → `Completed`.

FilePauseRepository:
- [ ] `it_should_find_the_usage_limit_wait_that_was_saved`: round trip and exact pretty-printed file text with `usage_limit_resets_at`.
- [ ] `it_should_find_no_usage_limit_wait_in_a_file_of_an_earlier_version`: a file without the field reads as no wait.

## End to end

- [ ] `test('the factory waits for the usage limit and starts again when resumed')` in `e2e-tests/tests/usage-limit.spec.js`: card shows the usage-limit wait, history has no `agent stalled`, `factory scheduler resume` lets the agent plan and the card asks to approve the plan. Passes with `scripts/run-tests.sh --e2e`.

## Documentation

- [ ] Update `docs/how-it-works.md` (an agent that hits the usage limit: no round, the factory waits until the reset, `run`/`resume` to go on) and `docs/server.md` (`scheduler.json` `usage_limit_resets_at`, status field, `limit:` line); verify by reading the changed sections against the specs.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent): with `FACTORY_HOME` in a temporary directory and `[agent] command` set to a script that prints the e2e fixture's usage-limit lines (resetsAt one hour ahead) and exits 1, start `factory serve --listen 127.0.0.1:<free port>`, add and plan a task in a scratch project; assert `factory history <task>` has one `agent started` and no `agent stalled`, `factory scheduler status` prints the `limit:` line with the reset time and `scheduler.json` holds `usage_limit_resets_at`; with the Playwright MCP browser on the served board assert the card reads "Waiting: the Claude usage limit resets at <HH:MM>" (screenshot); run `factory scheduler resume` and assert the status has no `limit:` line and a new session log appears. Stop the server and delete the temporary `FACTORY_HOME`.
