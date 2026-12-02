# Tasks

## 1. Walking skeleton

- [x] 1.1 Create every type and signature in design.md's Types & Signatures, in the files it names, wired end-to-end. This covers: `Readiness`, `DeclaredProgram` + `FactoryConfig::declared_programs`, the `ProgramFinder` port with `PathProgramFinder` and `FakeProgramFinder` (`Ports.programs`, `Ports::fake` finds everything), `GhLoginCache` in `MachineWiring`, `ReadinessChecker`/`ReadinessCheckerApi` in `Services`, `TaskError::ProjectNotReady` (code `project-not-ready`, replacing `NotReadyToRun`, and 409 in the HTTP mapping), the new constructor arguments of `TaskPlanner`/`PlanReviewer`/`TaskRunner`, `ReadinessView` on the project, board and init views, `TaskView.problem`, `Scheduler::with_problems`/`note_readiness` and `State.readiness`, and in the app `Readiness`, `Task.problem`, need `not-ready`, the `needOf`/`statusOf`/`waitingSentence` signatures, `ProjectNotReady`, and the `TaskScreen`/`TaskAside`/`TaskCard` props. Bodies are trivial: `check()` returns `Readiness::default()`, the views report ready, and `problem` is null. Update the existing tests that name `not-ready-to-run` to the new code only where the build needs it. Done when the workspace builds and every existing test passes.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_find_a_project_ready_when_nothing_is_missing`: fake ports and all 4 playbooks; `check()` has empty `missing`.
- [x] 2.2 `it_should_list_every_undeclared_playbook_in_phase_order`: a fresh `init` config; `missing` = the 4 "no playbook declared" sentences.
- [x] 2.3 `it_should_list_what_is_missing_in_readiness_order`: missing git, agent, gh, timeout 0, `cargo` and one playbook; exact order and sentences.
- [x] 2.4 `it_should_take_the_program_a_command_runs_first`: `declared_programs` skips `!` and `FOO=1`, dedupes `cargo build`/`cargo test` naming "the build command".
- [x] 2.5 `it_should_not_look_up_shell_builtins`: `cd web && npm test` gives no program.
- [x] 2.6 `it_should_name_the_check_that_needs_a_missing_program`: a planning check `openspec …` with `openspec` missing → "`openspec`, run by the planning check 'plan validates', was not found in the factory server's PATH (<path>)".
- [x] 2.7 `it_should_refuse_to_plan_in_a_project_that_is_not_ready`: `project-not-ready` "project '<p>' is not ready: …", task still in backlog, no worktree created.
- [x] 2.8 `it_should_refuse_to_plan_a_task_not_in_backlog_before_checking_readiness`: a building task in a project that is not ready → `illegal-move`.
- [x] 2.9 `it_should_refuse_to_build_in_a_project_that_is_not_ready`: the task stays in `ready-to-build`.
- [x] 2.10 `it_should_add_a_task_in_a_project_that_is_not_ready`: `add` succeeds.
- [x] 2.11 `it_should_refuse_to_run_when_an_earlier_phase_has_no_playbook`: a publishing task, planning has no playbook → `project-not-ready`, no agent started (replaces the `not-ready-to-run` tests in `task_runner.rs`).
- [x] 2.12 `it_should_report_readiness_after_init`: `init` reply has `readiness.ready: false` and the 4 playbooks; the text shows "not ready to run tasks yet:" lines.
- [x] 2.13 `it_should_list_projects_with_their_readiness`: `projects` JSON and text ("  not ready:" lines).
- [x] 2.14 `it_should_list_every_project_with_its_readiness`: `list --all` entries carry `readiness`; the text shows "not ready: …".
- [x] 2.15 `it_should_show_the_problem_line_in_the_task_status`: `TaskView` with `problem` set prints "problem: …"; `problem` is serialised as null when unset.
- [x] 2.16 `it_should_not_start_tasks_of_a_project_that_is_not_ready`: two projects; only the ready one's task starts; the other's task file is unchanged.
- [x] 2.17 `it_should_start_a_task_once_its_project_becomes_ready`: create the missing playbook; the next pass starts it with no `run`/`resume`.
- [x] 2.18 `it_should_show_why_a_task_of_a_project_that_is_not_ready_waits`: its queue entry `problem` is the `project-not-ready` message.
- [x] 2.19 `it_should_record_no_problem_when_a_run_finds_its_project_not_ready`
- [x] 2.20 `it_should_refuse_to_run_a_task_of_a_project_that_is_not_ready`: `POST …/run` → 409 `project-not-ready`.
- [x] 2.21 `it_should_announce_a_change_of_readiness`: playbooks added → `changed` with `task: null`; no event on the first pass, and none while unchanged.
- [x] 2.22 `it_should_carry_the_recorded_problem_in_task_views`: after a problem is recorded, `GET …/tasks/{t}` and `GET /tasks` carry `problem`.
- [x] 2.23 `it_should_answer_project_not_ready_with_409`: `POST …/plan` in a project that is not ready.
- [x] 2.24 `it("should need the project to be ready when an agent's move has no agent")`: `needOf` gives `not-ready`, and `agent-idle` when ready.
- [x] 2.25 `it("should say the project is not ready in the status line")`
- [x] 2.26 `it("should say the problem of an idle task in its status line")`
- [x] 2.27 `it("should show what is missing above the board of a project that is not ready")`
- [x] 2.28 `it("should not show the notice for a ready project")`
- [x] 2.29 `it("should disable Start planning in a project that is not ready")`: no `plan` call on click.
- [x] 2.30 `it("should offer no Start agent on a waiting card when the project is not ready")`: the sentence is "It is ready for planning, and no agent starts until the project is ready."
- [x] 2.31 `it("should say the last run's problem on an idle waiting card")`
- [x] 2.32 `it("should show the missing items beside a task of a project that is not ready")`: TaskAside, no "Start agent".
- [x] 2.33 `it("should show the problem beside an idle task")`: TaskAside.
- [x] 2.34 `it_should_not_look_up_shell_syntax`: `(cd web && npm run lint)`, `{ cargo fmt --check; }`, `: placeholder`, `[[ -f x ]]`, `command -v jq` and `exit 0` give no program.
- [x] 2.35 `it_should_not_look_up_a_program_the_shell_expands`: `~/bin/x run`, `$HOME/bin/x`, `${TOOLS}/x` and `$CARGO test` give no program.

## 3. Infrastructure adapters (TDD)

### PathProgramFinder

- [x] 3.1 `it_should_find_a_program_on_the_path`: `sh` is found, `no-such-program-xyz` is not.
- [x] 3.2 `it_should_find_a_relative_script_from_the_repository`: `./check.sh` in a temp dir is found from it, not from elsewhere.

### GithubPullRequestRepository with GhLoginCache

- [x] 3.3 `it_should_reuse_the_gh_login_check_within_a_minute`: a fake `gh` script counting its calls; two `check()`s within the TTL make one call.
- [x] 3.4 `it_should_check_that_gh_is_logged_in_if_the_repository_is_gone`: the repository folder removed, a logged-in `gh` → `check()` is `Ok`.

## 4. Verification

- [x] 4.1 Run `scripts/run-tests.sh --lint --rust --web --web-ui`; everything passes.
- [x] 4.2 Update the docs: README (Error codes: `project-not-ready` replaces `not-ready-to-run`; Configuration: readiness), `docs/how-it-works.md` (preflight is project readiness, all phases), `docs/server.md` (`readiness`, `problem`, the `changed` event with `task: null` on a flip), `docs/desktop-app.md`, and `docs/todo.md` §10 (requeue once fixed is done for readiness; the preflight now checks declared programs).
- [x] 4.3 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and `factory init` a scratch git repository. Check that `init` prints the 4 missing playbooks and `factory projects` shows "not ready:". Check that `factory add` succeeds, and that `factory plan` fails with `project-not-ready` and creates no worktree (`git worktree list`). Declare and create the 4 playbooks, plus `[commands] test = "no-such-tool test"`: `factory projects` names the missing `no-such-tool` with the server's PATH. Remove that command: the project is ready and `plan` succeeds. On the served board, with the Playwright MCP browser: the notice lists what is missing and "Start planning" is disabled while the project is not ready; both clear without a reload once it is ready. Then stop the server and delete the temporary `FACTORY_HOME`.
- [x] 4.4 Manual (human): in the Tauri window on a real project, log `gh` out (`gh auth logout`). Within about a minute the board shows the project not ready, and a task waiting on an agent reads "Waiting on you: the project is not ready". Log back in: the notice goes away and the scheduler starts the task by itself. Also judge the notice's look.
