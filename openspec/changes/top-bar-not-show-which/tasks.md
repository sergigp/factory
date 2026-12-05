## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures`, wired end to end, with trivial bodies: `ClaudeUsage` (`from_log_tail` → `None`, `holds_at` → `false`) registered in `domain/agent/mod.rs`; `ClaudeUsageView` + `From<ClaudeUsage>` registered in `views/mod.rs`; `SchedulerView.claude_usage` (`#[serde(default)]`, `None` at every construction site incl. `factory-cli` `run.rs`/`scheduler.rs` and tests); `TaskView.title_pending` (`#[serde(default)]`, `false` in both `From` impls); `State.claude_usage`, `CLAUDE_USAGE_TAIL_BYTES`, `note_claude_usage` (no-op), `claude_usage` (→ `None`) in the scheduler; `Factory.titling`, `with_title_pending` (returns the reply), `mark_titling`/`unmark_titling` (no-ops); `ask_with_problems` renamed `ask_with_server_fields` and called from `http/tasks.rs` and `http/projects.rs`; `InMemoryAppAgent::holding`/`release`; TS `ClaudeUsage`, `Task.title_pending?`, `SchedulerStatus.claude_usage?`, fake factory/board builders defaulting `title_pending: false` and `claude_usage: null`; `agentsAtWork` (→ `[]`), `claudeUsageText` (→ `undefined`), `isTitlePending` (→ `false`) in `task-text.ts`; `AgentsAtWork`, `ClaudeUsageLabel` in `Board.tsx` (rendered, top bar still shows `inProgressSummary`), `TitlePendingCard` in `TaskCard.tsx` (unused), `Dialog` `focusSelf` prop (ignored). Done when `cargo build` passes and `scripts/run-tests.sh --rust --web` passes unchanged.

## Behaviour

- [x] `it_should_answer_an_add_with_the_title_pending` (http/tests.rs): mark the task titling before announcing an add, overlay `title_pending` on add answers and on task/tasks/board reads; update `it_should_title_an_added_task_soon_after` to expect `title_pending: true` in the answer.
- [x] `it_should_clear_the_title_pending_once_the_title_is_stored` (http/tests.rs): `Factory::title` unmarks after `Command::Title`.
- [x] `it_should_clear_the_title_pending_and_publish_a_change_if_the_title_fails` (http/tests.rs): unmark and publish `changed` on a failed title.
- [x] `it_should_answer_an_edit_with_the_title_pending` (http/tests.rs): edits mark titling too; update `it_should_title_an_edited_task_again`.
- [x] `it_should_not_mark_the_title_pending_if_an_edit_keeps_the_title` (http/tests.rs): mark only when the reply's task has no title.
- [x] `it_should_report_the_claude_usage_an_agent_at_work_printed` (scheduler/tests.rs): `status()` reads the running sessions' log tails outside the lock and reports `claude_usage`; update existing expected `SchedulerView`s.
- [x] `it_should_read_the_five_hour_usage_of_the_last_rate_limit_event` (domain/agent/claude_usage.rs): parse the last `rate_limit_event` with `unifiedWindows.five_hour`, percent rounded.
- [x] `it_should_read_no_usage_without_a_five_hour_window` (claude_usage.rs): other lines and events without the window give `None`.
- [x] `it_should_skip_a_line_cut_short` (claude_usage.rs): a tail starting mid-line still yields the event.
- [x] `it_should_report_the_latest_claude_usage_of_a_log` (scheduler/tests.rs): the latest event of a log replaces the kept usage.
- [x] `it_should_keep_the_claude_usage_after_the_session_ends` (scheduler/tests.rs): `session_ended` reads the ended session's log; usage kept in `State`.
- [x] `it_should_report_no_claude_usage_once_it_resets` (scheduler/tests.rs): `holds_at` compares with the clock; null at or after the reset.
- [x] `it_should_keep_the_last_claude_usage_if_a_log_says_none` (scheduler/tests.rs): a log with no usage event leaves the kept usage.
- [x] `it("should show each agent at work across every project in the top bar")` (Board.test.tsx): render `AgentsAtWork` from `agentsAtWork`.
- [x] `it("should list the agents at work oldest first, naming other projects")` (task-text.test.ts): ordering and "<project>: " prefix.
- [x] `it("should leave out the elapsed time of an agent whose start is not known")` (task-text.test.ts).
- [x] `it("should say no agent is at work")` (Board.test.tsx).
- [x] `it("should show no task counts in the top bar")` (Board.test.tsx): drop the in-progress status and `inProgressSummary`; remove "should count the tasks in progress by phase and no cancelled tasks".
- [x] `it("should show the agents first, then the usage, the queue, the project menu and the actions")` (Board.test.tsx): top bar order; replaces the status-first order test.
- [x] `it("should show the Claude usage in the top bar")` (Board.test.tsx): `ClaudeUsageLabel` from `claudeUsageText`.
- [x] `it("should say the Claude usage and when it resets")` (task-text.test.ts): today vs another day via `clock`.
- [ ] `it("should not show the Claude usage once it has reset")` (Board.test.tsx).
- [ ] `it("should say nothing of the Claude usage when unknown or reset")` (task-text.test.ts): null, absent, past.
- [ ] `it("should show a skeleton while the title is being made")` (TaskCard.test.tsx): `isTitlePending` → `TitlePendingCard` with spinner and "Naming the task…", CSS for the skeleton and spinner.
- [ ] `it("should show the description if the title is not being made")` (TaskCard.test.tsx).
- [ ] `it("should open with the focus on the dialog, not on a row")` (QueueDialog.test.tsx): `Dialog` `focusSelf` → `tabIndex={-1}`, `focus()` after `showModal()`, `.dialog:focus { outline: none }`; `QueueDialog` passes it.
- [ ] `it("should read the scheduler again every 5 seconds while an agent is at work")` (useBoard.test.ts): `useScheduler` watches while `running.length > 0`.
- [ ] `it("should not read the scheduler on a timer while no agent is at work")` (useBoard.test.ts).

## End to end

- [ ] Fake support: the e2e title agent (`e2e-tests/fakes/agent.mjs`) waits while `$E2E_STATE/title-hold` exists, with `holdTitle()`/`releaseTitle()` in `e2e-tests/helpers/`; the fake agent's `tick-and-hold` step first prints an allowed `rate_limit_event` with `unifiedWindows.five_hour` `{utilization: 0.64, resetsAt: <now + 2 h>}`.
- [ ] `titles.spec.js` › "the board shows a task by the title the agent made": with the title held, the Backlog card shows "Naming the task…" and not the description; after release, the titled card.
- [ ] `build-progress.spec.js`: while the agent holds, the top bar shows "Add due dates · building" and "Claude usage: 64% · resets <time>".

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] Agent check, top bar and usage: start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temp dir and a project whose `[agent] command` is a fake script that prints a five-hour `rate_limit_event` at 0.64 then sleeps; build a task; with the Playwright MCP browser on the served board assert the top bar text "<title> · <phase> · <elapsed>" and "Claude usage: 64% · resets <time>", no "tasks in progress", and `GET /scheduler` `claude_usage` `{percent: 64, …}`; screenshot.
- [ ] Agent check, skeleton: same server with a title agent command that sleeps 10 s before answering; add a task from the New task dialog; assert the Backlog card reads "Naming the task…" (no description) and `GET /projects/-/tasks/<t>` has `title_pending: true`; then the titled card; screenshot both.
- [ ] Agent check, Queue dialog: with two queued tasks, click "Queue · 2"; assert `document.activeElement` is the dialog and its computed `outline-style` is `none`, no row button focused; press Tab and assert the focused button's outline is the 2px ring; screenshot. Stop the server and delete the temp `FACTORY_HOME`.
