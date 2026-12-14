# Tasks

## Walking skeleton

- [x] Create every type and signature of `## Types & Signatures` with trivial bodies and wire them end to end, no new behaviour: `Task.auto_build` (`#[serde(default, skip_serializing_if = …)]`) defaulting to false in `Task::create`, `Task::with_auto_build` setting it, `AUTO_BUILD`; `TaskCreatorApi::add/create` taking `auto_build` and calling `with_auto_build`; `Command::Add.auto_build` (`#[serde(default)]`) passed by `api::commands`; `TaskView.auto_build` filled from the task; `AddRequest.auto_build` (absent or null → false) mapped in `http/tasks.rs::add`; `factory add --auto-build` (clap flag, passed by `cli::add::run`); desktop `Task.auto_build` in `api/factory.ts` and `api/wire/task.ts` (parsed, false when absent), `Factory.add(…, autoBuild)` in `http-factory.ts` (sends `auto_build`) and `fake-factory.ts`/`fake-task.ts` (stores it), `addTask(…, autoBuild)` in `app/moves.ts` (suffixed retries keep it), `NewTaskDialog` passing `false`; every test data builder and expected view gets `auto_build: false`. Done when `cargo build` passes and `scripts/run-tests.sh --rust --web` passes with every existing test.

## Behaviour

- [ ] Add a task that builds by itself: CLI flag, HTTP body and New task dialog checkbox ("Auto build", unchecked, hint, both add buttons, disabled while adding and in the added state). Tests: `it_should_add_a_task_that_builds_by_itself`, `it_should_add_a_task_that_waits_for_approval_by_default` (core `api/tests/add.rs`); `it_should_add_a_task_that_builds_by_itself`, `it_should_add_a_task_that_waits_for_approval_if_auto_build_is_absent`, `it_should_fail_to_add_if_auto_build_is_not_a_boolean` (`factory-server/src/http/tests.rs`); `it_should_add_a_task_that_builds_by_itself` (`cli/add.rs`); `should offer auto build unchecked`, `should add and plan a task that builds by itself`, `should add to the backlog a task that builds by itself`, `should add a task that waits for approval if auto build is unchecked`, `should lock auto build once planning is refused` (`NewTaskDialog.test.tsx`); `should answer an added task that builds by itself` (`api/factory-contract.ts`).
- [ ] Plan passes on an auto-build task: `Task::advance` moves planning `done` with a passed gate straight to building with event `auto build` and the note `build` would leave; the desktop fake's `planReady` does the same. Tests: `it_should_build_a_planned_task_by_itself_if_it_builds_by_itself`, `it_should_carry_the_revised_plan_into_building_if_it_builds_by_itself`, `it_should_keep_a_task_that_builds_by_itself_in_planning_if_its_gate_fails`, `it_should_wait_for_approval_if_the_task_does_not_build_by_itself` (`api/tests/advance.rs`); `it_should_run_on_into_building_if_the_task_builds_by_itself` (`api/tests/run.rs`); `should build a planned task by itself if it builds by itself` (`fake-factory.test.ts`).
- [ ] Say that a task builds by itself: CLI short status line in backlog/planning; task screen side line in backlog/planning; "When you will be asked" sentence while planning; history sentence and activity note for `auto build`. Tests: `it_should_say_a_planning_task_builds_by_itself`, `it_should_not_say_auto_build_once_building` (`cli/status.rs`); `should say a backlog task builds by itself`, `should not say auto build once building`, `should say building starts by itself while planning a task that builds by itself` (`TaskScreen.test.tsx`); supported by `should say the plan went to building by auto build` (`history-sentence.test.ts`), `should say an auto build move with its note` (`activity-rows.test.ts`), `should say when you will be asked while planning a task that builds by itself` (`state-card-text.test.ts`).

## Adapters

- [ ] File task repository: `it_should_read_a_task_stored_before_auto_build_as_waiting_for_approval`, `it_should_store_auto_build_only_when_it_is_on` (`infrastructure/repositories/file_task_repository.rs`).

## End to end

- [ ] `e2e-tests/tests/auto-build.spec.js` · `a task added with auto build is planned and built without approval`, following `happy-path.spec.js`'s helpers (`scriptAgent({ planning: ['plan'] })`).

## Documentation

- [ ] Document `factory add --auto-build` in `README.md` and `skills/factory/SKILL.md` where `factory add` is described: one line saying the plan goes to building without approval.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] CLI check against a real server with a temporary `FACTORY_HOME` (never `~/.factory`) on a scratch git repository initialised with `factory init`: `factory add "Add due dates" --auto-build` prints `#1 added · backlog · …`, `factory status 1 --json` has `"auto_build": true`, `factory status 1` (after `factory plan 1`) prints the `auto build: builds once the plan is ready, without approval` line; `factory add "Other"` gives `"auto_build": false`.
- [ ] Desktop check with `npm run dev:fake` (as the repository's CLAUDE.md says: own free port, stopped by port) driven by the Playwright browser: the New task dialog shows "Auto build" unchecked with its hint; ticking it and "Add and start planning" adds a task whose screen shows "Auto build · builds once the plan is ready, without your approval" while planning; once the fake's plan is ready the task is in Building, the Activity shows "Planning → Building" with "auto build", and no "The plan waits for your approval" card appears. Screenshot of the dialog and of the task screen.
