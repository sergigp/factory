# Tasks

## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures`: `PhaseClock` with `replay` in `crates/factory-core/src/domain/task/phase_clock.rs` (declared in the aggregate's `mod.rs`), `Task::phase_clock` (the event constants it needs made `pub(crate)`), `PhaseClockView` in `crates/factory-core/src/views/phase_clock_view.rs`, `TaskView.phase_clock` filled in `From<Task>`; in the desktop, `PhaseClock`, `Task.phase_clock?` and `Task.agent_started_at?` in `apps/desktop/src/api/factory.ts`, `lasted` in `apps/desktop/src/app/time.ts` (with `elapsed` calling it), and the private `phaseTime` and `agentElapsed` in `apps/desktop/src/board/task-text.ts`, used by `statusOf` and `schedulerLine` in place of their inline `agent_started_at === null` checks. Bodies keep today's behaviour: `replay` returns `{ seconds: 0, since: None }`, `phase_clock` returns `None`, `phaseTime` reads `agent_started_at` as the status line does now, `agentElapsed` is today's check. The fake factory (`fake-seed.ts`, `fake-task.ts`) and the TypeScript test builders that write whole tasks set `phase_clock: null`. Done when `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web` pass with no new test.

## Behaviour

- [x] `api/tests.rs`: `it_should_give_the_time_in_the_phase_of_a_task_at_work`: a planning task entered at +60 s with an agent running has `phase_clock` `{ seconds: 0, since: +60 s }`.
- [ ] `api/tests.rs`: `it_should_count_only_the_current_phase`: a task approved into building at +7200 s has `{ seconds: 0, since: +7200 s }`.
- [ ] `api/tests.rs`: `it_should_stop_the_phase_clock_while_the_task_waits_on_a_human`: needs-human at +600 s, blocked → `{ seconds: 600, since: None }`.
- [ ] `api/tests.rs`: `it_should_start_the_phase_clock_again_once_a_human_answers`: answered at +3600 s → `{ seconds: 600, since: +3600 s }`.
- [ ] `api/tests.rs`: `it_should_keep_the_phase_clock_running_while_the_gate_fails_under_the_cap`: one gate failed in building → the clock still runs from the phase entry.
- [ ] `api/tests.rs`: `it_should_stop_the_phase_clock_when_the_round_cap_is_passed`: three gates failed at +60, +120, +180 s in building → `{ seconds: 180, since: None }`.
- [ ] `api/tests.rs`: `it_should_stop_the_phase_clock_when_the_worktree_is_lost`: worktree missing at +300 s → `{ seconds: 300, since: None }`.
- [ ] `api/tests.rs`: `it_should_start_the_phase_clock_stopped_after_a_plan_gap`: plan-gap move into planning at +60 s, answered at +120 s → `{ seconds: 0, since: +120 s }`.
- [ ] `api/tests.rs`: `it_should_give_no_phase_clock_outside_the_phases_an_agent_works_in`: a ready-to-build task has `phase_clock: None`.
- [ ] `TaskCard.test.tsx`: `it("should show for how long the task has been in its phase on a card")`, replacing "should show for how long the agent has worked on a card": `{ seconds: 600, since: NOW - 55 min }` reads "Agent is building · 1 h 05 min".
- [ ] `TaskCard.test.tsx`: `it("should show the stopped phase time of a task that waits on you")`: `priority-levels` with `{ seconds: 2400, since: null }` reads "Waiting on you: 2 findings to decide · 40 min".
- [ ] `TaskCard.test.tsx`: `it("should show a running agent without a time if the factory does not send its phase time")`: no `phase_clock` and no `agent_started_at` key → "Agent is building", no "NaN" on the card.
- [ ] `LogsTab.test.tsx`: `it("should say an agent is at work if the factory does not send when it started")`: the Logs tab of a running task with no `agent_started_at` key starts with "An agent is at work.".
- [ ] `task-text.test.ts`: `it("should leave the times out if they are not valid times")`: `phase_clock.since` and `agent_started_at` "not a time" → status "Agent is building", scheduler line "An agent is at work.".

## End to end

- [ ] `e2e-tests/tests/live-updates.spec.js`: in `the board follows an agent and another client without a reload`, after the first "Agent is planning", assert the Planning card's status reads exactly "Agent is planning · <1 min".

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Phase clock against the real program: with FACTORY_HOME in a temporary directory, set up a factory as `e2e-tests/helpers/factory.js` does (a git repo, `factory init`, its config pointing the agent at `e2e-tests/fakes/agent.mjs` with `E2E_STATE` scripting `planning: hold`), start `factory serve --listen 127.0.0.1:<free port>` from a build with the `web-ui` feature, add a task and `factory plan` it. In the Playwright MCP browser, the Planning card reads "Agent is planning · <1 min"; screenshot it. `curl` `GET /tasks`: the task's `phase_clock` has `since` set.
- [ ] Clock stopped for a human: script `planning: ask` and release the held agent (or plan a second task with `ask`); once the task is blocked, `curl` `GET /tasks` twice at least 60 s apart: the same `phase_clock` both times, `since` null; the card reads "Waiting on you: 1 question · <time>" and the same text after the board's next 30 s refresh; screenshot it. Answer with the CLI (`factory question answer` then `factory answer <task>`, as `next_steps` says): `GET /tasks` shows `since` set again, `seconds` unchanged.
- [ ] Old server, no NaN: route the board's `GET /tasks` responses in the Playwright MCP browser through a handler that deletes `phase_clock` and `agent_started_at` from every task, with a planning agent held; the Planning card reads "Agent is planning", the page text contains no "NaN", and the task's Logs tab starts with "An agent is at work."; screenshot the card. Then release the agents, stop the server and delete the temporary FACTORY_HOME.
