# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end, with trivial bodies: `AgentHost::stop_session` records nothing and `stops_session` returns `false` (the `stopped_sessions` field added); `ClaudeAgentRunner`'s `wait` takes the session and its two cancel messages exist unused; `Run.halted` and `State.halted` default to `false`/empty; `Scheduler::halt` returns a `Halt { stopped: false }` at once; `scheduler/halt.rs` with `Halt`, `refused` doing nothing and `Drop` doing nothing; `Scheduler::record_problem` extracted from `remember_problem` (same behaviour); `tasks::cancel` registered on `{task}/cancel` before `{verb}`, parsing `CancelRequest` and calling `factory.execute(Command::Cancel { … })` as `act` did, and `cancel` removed from `act`'s verbs; `StoppableAgents` and `works_until_stopped` in `crates/factory-server/src/test_support.rs`; `endedLabel` in `apps/desktop/src/board/task-text.ts` returning `undefined`. The `CancelledDialog` removal waits for its Board behaviour task. Done when `cargo build` passes and `scripts/run-tests.sh --rust --web-ui --web` passes unchanged.

## Behaviour

- [x] `it_should_stop_the_agent_at_work_on_a_task_it_cancels` (`crates/factory-server/src/http/tests.rs`): `POST …/cancel` halts the task in the scheduler, which stops its session through `AgentHost::stop_session`, before cancelling; the stopped run records no stall, no problem, no `run-failed`.
- [x] `it_should_record_a_problem_if_a_cancel_that_stopped_an_agent_is_refused` (`http/tests.rs`): a refused cancel that stopped an agent records "the agent was stopped for a cancel that was refused: <message>" through `Halt::refused`, and no pass restarts the task.
- [ ] `it_should_stop_the_session_of_a_task_it_halts` (`crates/factory-server/src/scheduler/tests.rs`): `halt` waits for the session to end (up to `HALT_GRACE`); status lists nothing running; no problem, no `RunFailed`.
- [ ] `it_should_leave_the_other_runs_alone_when_it_halts_one` (`scheduler/tests.rs`): halting one task leaves the other task's session at work until it ends as scripted.
- [ ] `it_should_start_no_further_agent_for_a_task_halted_while_getting_ready` (`scheduler/tests.rs`): `may_go_on` says no for a halted run; a run held in its preflight starts no agent once released.
- [ ] `it_should_start_no_run_for_a_halted_task` (`scheduler/tests.rs`): `admit` passes over and `reserve` refuses (`already-running`) a key in `State.halted`; dropping the `Halt` lets a pass start it.
- [ ] `it_should_not_start_again_a_task_whose_cancel_was_refused` (`scheduler/tests.rs`): `Halt::refused` after a stop records the problem; the queue shows it and `schedule` starts nothing.
- [ ] `it_should_record_no_problem_if_a_halt_that_stopped_nothing_is_refused` (`scheduler/tests.rs`): `refused` of a `Halt` that stopped nothing records nothing.
- [ ] `it("should show a column per phase with its tasks, the latest first")` (changed, `apps/desktop/src/board/Board.test.tsx`): `Board` keeps cancelled tasks and puts them in the Closed column ("Closed · 5").
- [ ] `it("should count the tasks in progress and no cancelled tasks")` (`Board.test.tsx`): the "<n> cancelled" link is removed from the top bar.
- [ ] `it("should open the settings and a new task")` (`Board.test.tsx`): replaces the test that opened the cancelled dialog; delete `CancelledDialog.tsx`, `CancelledDialog.test.tsx`, its use in `App.tsx` and `{ name: "cancelled" }` in `app-context.ts`.
- [ ] `it("should show the columns of a project whose only tasks are cancelled")` (`Board.test.tsx`): the empty state shows only for a project with no task at all.
- [ ] `it("should show a cancelled card quietly with the day it was cancelled")` (`apps/desktop/src/board/TaskCard.test.tsx`): a cancelled card is quiet and shows `endedLabel(task)`, no status line, no button.
- [ ] `it("should say when a task the factory is done with ended")` (`apps/desktop/src/board/task-text.test.ts`): `endedLabel` gives "Closed <day> <Mon>", "Cancelled <day> <Mon>", or undefined.
- [ ] `it("should say the agent at work is stopped")` (`apps/desktop/src/dialogs/CancelDialog.test.tsx`): the cancel dialog lists "The agent at work on it is stopped." first while `agent_running`.

## Adapters

- [ ] `ClaudeAgentRunner` — `it_should_stop_the_agent_and_what_it_started_if_its_task_is_cancelled`: `AgentHost::stop_session` records the log and `wait` stops that session's group (SIGTERM, grace, SIGKILL), failing with "the agent was stopped: its task was cancelled".
- [ ] `ClaudeAgentRunner` — `it_should_leave_an_agent_alone_if_another_task_is_cancelled`: a stop for another log does not touch this session, which ends `Completed`.
- [ ] `ClaudeAgentRunner` — `it_should_start_no_agent_whose_task_was_cancelled`: `run` checks `stops_session` before spawning and fails with "the agent was not started: its task was cancelled", creating no log.

## End to end

- [ ] `e2e-tests/tests/cancel.spec.js` — `test('a task whose agent is at work is cancelled from its screen and shows in Closed')`: agent holds in planning; cancel from the task screen; notice "Cancelled. The branch <slug> is kept."; card "Cancelled <date>" in the Closed column; `factory.status` has `phase: 'cancelled'` and `agent_running: false`.
- [ ] `e2e-tests/tests/refusals.spec.js` — in the uncommitted-work cancel test, replace the "1 cancelled" link check with the card in the Closed column.

## Documentation

- [ ] Update `docs/desktop-app.md` (S2: cancelled tasks are shown in Closed), `docs/phases.md` ("Cancelled": an agent at work is stopped first), `docs/server.md` (the cancel route stops the task's agent) and `docs/testing.md` (`cancel.spec.js` in the e2e table).

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Manual (agent), CLI: with `FACTORY_HOME` in a temporary directory, start `factory serve --listen 127.0.0.1:<free port>` over a project whose agent command is a script that prints its pid to a file and sleeps 600 s; `factory plan` a task, wait for `agent_running: true`, run `factory cancel <task>`; assert the reply shows `[cancelled]`, the pid from the file is no longer alive within 10 s, `factory status <task> --json` has `agent_running: false` and `factory history <task>` has no `agent stalled`. Stop the server and delete the temporary home.
- [ ] Manual (agent), board: with the same server, open the served board with the Playwright MCP browser; assert the Closed column holds the cancelled task's card reading "Cancelled <day> <Mon>", the top bar has no "cancelled" link, and take a screenshot. Stop the server and delete the temporary home.
