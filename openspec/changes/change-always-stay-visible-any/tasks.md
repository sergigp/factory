## Walking skeleton

- [x] Create every type and signature of design.md's `## Types & Signatures` in the files it names, wired end to end: `PlanProgress` (`of` returns `None`), `PlanFile`, `PlanRepository` + `FilePlanRepository` (`find` returns `Ok(None)`), `TaskSummary.plan_progress` (`None` in `TaskLister::summarise` and in `test_support::idle`), `TaskLister::new` taking `plans` (constructed in `Services`, `wiring::task_lister` and `test_support::task_lister`), `PlanProgressView` + `TaskView.plan_progress` (`None` from `Task`, mapped from `TaskSummary`), module declarations; app `PlanProgress` and `Task.plan_progress` (`null` in the fake's tasks and the test builders), `plan-files.ts` (`planFilesInOrder` returns its input, `planFileName` strips the folder as `PlanViewer` does today, `planFileLabel` returns the name, `taskListProgress` returns `undefined`), `buildProgressText` and `anyAgentBuilding` (return `""` and `false`), `WATCH_EVERY_MS` and `useFactory`'s unused `watchWhile`, private `BuildProgress` and `Change` components (not rendered yet). Done when `cargo build` passes and every existing Rust and web test passes.

## Behaviour

- [x] `it_should_show_the_build_progress_of_a_building_task`: `TaskLister` reads the building task's `tasks.md` through `FilePlanRepository` and `PlanProgress::of`, and `factory list` shows it.
- [x] `it_should_count_ticked_and_open_checkboxes`: `PlanProgress::of` counts `- [ ]` and `- [x]` lines.
- [x] `it_should_count_nested_and_starred_checkboxes`: indentation, `*` bullets and `[X]` count; a box with no bullet does not.
- [x] `it_should_have_no_progress_without_checkboxes`: `None` when the list has no checkbox line.
- [x] `it_should_show_the_build_progress_on_the_board`: the board's lister (`wiring::task_lister`) gives the same progress.
- [x] `it_should_show_no_build_progress_if_the_task_is_not_building`: only tasks in building read their plan.
- [x] `it_should_show_no_build_progress_if_the_plan_has_no_task_list`: a missing `tasks.md` is `None`.
- [x] `it_should_show_no_build_progress_if_the_task_list_leaves_the_worktree`: a plan folder that links outside the worktree gives `None`.
- [x] `it("should show the build progress of a building task")` (TaskCard): "2 of 5 tasks done" and the "Build progress" bar.
- [x] `it("should show no build progress if none is known")` (TaskCard): nothing shown for a null `plan_progress`.
- [ ] `it("should list the plan's files in reading order")` (PlanViewer): proposal, design, tasks, then the rest by path; proposal selected.
- [ ] `it("should put proposal, design and tasks first, then the rest by path")` (plan-files): `planFilesInOrder` over relative paths.
- [ ] `it("should order files whose paths carry the plan folder")` (plan-files): same order with the folder prefix.
- [ ] `it("should start on the task list if the plan has no proposal")` (PlanViewer): the first in order is selected.
- [ ] `it("should show the task list's progress in its tab")` (PlanViewer): "tasks.md · 3/8".
- [ ] `it("should count ticked and open checkboxes")` (plan-files): `taskListProgress` follows the server's rule.
- [ ] `it("should have no progress without checkboxes")` (plan-files): `undefined` without checkbox lines.
- [ ] `it("should keep the file chosen when the plan is read again")` (PlanViewer): selection survives new contents.
- [ ] `it("should show the change below the questions")` (TaskScreen): region "Change" under the questions panel.
- [ ] `it("should show the change below the findings")` (TaskScreen).
- [ ] `it("should show the change below the checks")` (TaskScreen).
- [ ] `it("should say a backlog task has no plan files yet")` (TaskScreen): the Change section's empty message; the overview no longer renders its own plan viewer.
- [ ] `it("should keep the file chosen when the task's need changes")` (TaskScreen): the Change section lives outside the keyed panel.
- [ ] `it("should give a building task its progress from its task list")` (fake-factory): the fake's board fills `plan_progress` with `taskListProgress`.
- [ ] `it("should read the board again every 5 seconds while an agent builds")` (useBoard): `watchWhile` with `anyAgentBuilding` schedules a read every `WATCH_EVERY_MS`.
- [ ] `it("should stop reading the board on a timer once no agent builds")` (useBoard): no timer once `watchWhile` is false.
- [ ] `it("should read a task again every 5 seconds while its agent runs")` (useBoard): `useTaskDetail` watches `agent_running`.
- [ ] Readability CSS in `App.css`: ticked checklist items muted and struck through, heading sizes by level with a rule above `h2`, the card's progress bar (visual only; checked in Verification).

## End to end

- [ ] Fake agent (`e2e-tests/fakes/agent.mjs`): planning behaviour `plan-with-tasks` (proposal.md, design.md, tasks.md with 3 boxes in `plan/<slug>/`) and building behaviour `tick-and-hold` (ticks one box, commits, holds until released, then ticks the rest, commits and reports done).
- [ ] `tests/build-progress.spec.js` `'the board and the task follow a build as it ticks its tasks'`: card "1 of 3 tasks done", task screen tabs proposal.md, design.md, "tasks.md · 1/3", then the task leaves building after release.
- [ ] `tests/findings.spec.js`: add the step that the task waiting on findings shows the region "Change" with its plan's tabs below the findings.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] Manual (agent), board: start `npm run dev:fake` in `apps/desktop`, open it with the Playwright MCP browser; assert the building card "A --json flag on the list command, for scripts." shows "<done> of <total> tasks done" and a progressbar named "Build progress"; take a screenshot.
- [ ] Manual (agent), task screen: in the same page open a task waiting on findings; assert the region "Change" below the findings with tabs in order proposal.md, design.md, tasks.md, specs…; open tasks.md and assert with `browser_evaluate` that a ticked item's computed `text-decoration-line` is `line-through` and an open item's is `none`; take a screenshot. Stop the dev server.
