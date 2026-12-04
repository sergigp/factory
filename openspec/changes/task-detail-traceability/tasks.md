## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end: `PlanGap` (`domain/task/plan_gap.rs`, declared in `mod.rs`), `Task::plan_gap` returning `None`, `PlanGapView` (`views/plan_gap_view.rs`, declared in `mod.rs`), `TaskView.plan_gap` filled from `task.plan_gap()` (plus `plan_gap: None` wherever a `TaskView` is built by hand: `test_support.rs`, `project_board_view.rs` tests, `task_view.rs` tests); in the app `PlanGap`, `Task.plan_gap`, the `"plan-gap"` `Need` (handled in every exhaustive switch with the blocked behaviour for now), `phase-path.ts` and `history-lines.ts` returning trivial values, and `PlanGapPanel`, `PlanGapDecision`, `PhasePath`, `HistoryList` rendering nothing yet, `HistoryList` used by `TaskAside` in place of the inline history list with the same output, `PhasePath` placed in the "Phase" section. Done when `cargo build` and `scripts/run-tests.sh --rust --web-ui --web` pass with no new behaviour and no new tests.

## Behaviour

- [x] `it_should_say_where_a_plan_gap_sent_the_task_back_from` (api/tests.rs): `Task::plan_gap` derives the gap from the latest phase move and `blocked`.
- [x] `it_should_give_no_plan_gap_once_the_task_is_answered` (api/tests.rs): no gap once `blocked` is cleared.
- [x] `it_should_give_no_plan_gap_if_the_task_is_blocked_for_another_reason` (api/tests.rs): no gap when `blocked` is not the reason the plan-gap move set.
- [x] `it("should say where a plan gap sent the task back from and offer to decide")` (board/WaitingStrip.test.tsx): the fake's "plan" decision sends the task back to planning blocked by the gap with `plan_gap` (fake `answer` and `settle`), `needOf` gives "plan-gap", the waiting card says "Sent back from <Phase>: the plan must change." and offers "Decide" only.
- [x] `it("should ask for a decision if a plan gap blocks the task")` (board/task-text.test.ts): need, waits on you, and status line "Waiting on you: decide how the plan changes"; absent `plan_gap` stays "blocked".
- [x] `it("should show a plan gap as the question to decide")` (task/TaskScreen.test.tsx): `TaskMain` shows `PlanGapPanel` with its heading, the reason under "To decide", the code-kept sentence and the sessions.
- [x] `it("should send the decision on a plan gap to the planner")` (task/TaskAside.test.tsx): `PlanGapDecision` sends the decision as the answer's comment and notifies "Decision sent. An agent resumed planning.".
- [x] `it("should fail to send a decision on a plan gap if none is written")` (task/TaskAside.test.tsx): the send button stays disabled for an empty or blank field.
- [x] `it("should show the phases the task went through, with the pass of a phase it came back to")` (task/TaskAside.test.tsx): `PhasePath` lists `phasePath` steps with `stepLabel`, the last as the current step.
- [x] `it("should list the phases in the order the task entered them")` (task/phase-path.test.ts).
- [x] `it("should count the passes of a phase the task came back to")` (task/phase-path.test.ts): 2nd, 3rd and 4th pass labels.
- [x] `it("should show no phase path for a task in the backlog")` (task/TaskAside.test.tsx): `PhasePath` renders nothing for a single step.
- [x] `it("should give only the backlog for a task that never left it")` (task/phase-path.test.ts).
- [x] `it("should show the reason of a plan gap once in the history")` (task/TaskAside.test.tsx): `HistoryList` says the lines of `historyLines`, the repeated move note dropped.
- [ ] `it("should drop the note of a move that repeats the report before it")` (task/history-lines.test.ts): `done` and `plan-gap` moves.
- [ ] `it("should keep the note of a move that says something else")` (task/history-lines.test.ts).
- [ ] `it("should cut a long note in the history behind more")` (task/TaskAside.test.tsx): "more" shows the full sentence and becomes "less".
- [ ] `it("should cut a note longer than 140 characters")` (task/history-lines.test.ts): `sentence` cut with "…", `full` whole.
- [ ] `it("should keep a note of 140 characters whole")` (task/history-lines.test.ts).
- [ ] `it("should open the log of the session an agent started from the history")` (task/TaskAside.test.tsx): the fake's `startAgent` records "agent started" with an open session; "Open log" on that entry opens the log dialog on it.
- [ ] `it("should link an agent start to the session it started")` (task/history-lines.test.ts).
- [ ] `it("should link no session if none started after the previous agent start")` (task/history-lines.test.ts).

## End to end

- [ ] `a finding decided as "change the plan" sends the task back to planning` (e2e-tests/tests/findings.spec.js): change its steps to the new waiting card ("Sent back from Verification: the plan must change.", "Decide"), the plan-gap panel with the reason under "To decide", the "Phase path" ending with "Planning · 2nd pass", the reason once in the history, "Open log" on an "An agent started verification." entry opening the log dialog, and the decision sent through "Your decision for the planner" and "Send decision, plan again"; the revised plan still carries the decision.

## Documentation

- [ ] `docs/desktop-app.md`: describe the plan-gap panel and decision, the phase path, and the history's "more" and "Open log" where it describes the task screen.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --lint` and `scripts/run-tests.sh --rust --web-ui --web --e2e`; all pass.
- [ ] On the fake board (`npm run dev:fake` in `apps/desktop`), driven with the Playwright MCP browser: decide `priority-levels`' findings as "The code is right, change the plan" and send; assert the waiting card reads "Sent back from Verification: the plan must change." with "Decide" and no "Open worktree"; open it and assert the plan-gap panel heading, the reason under "To decide", the "Phase path" with "Planning · 2nd pass", the reason once in the history, and "Send decision, plan again" disabled until a decision is typed; screenshot the board card and the task screen.
- [ ] On the same fake board: send feedback of over 140 characters on `add-due-dates`, assert its history entry is cut with "…" and "more" and shows the whole text after "more"; start an agent on an idle task and assert "Open log" on its "An agent started …" entry opens the "Agent session" dialog with the log name; screenshot both.
- [ ] With `FACTORY_HOME` in a temporary directory and a temporary git repository set up with `factory init`, add a task, then edit its stored record into one blocked by a plan gap from building (a `plan-gap` history move from building into planning with note R, `blocked` "plan gap: R"); run `factory status <task> --json` and assert `plan_gap` is `{"from":"building","reason":"R"}`; then delete both temporary directories.
