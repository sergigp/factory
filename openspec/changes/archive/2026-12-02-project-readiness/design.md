# Design

## Review

- Readiness is project-level and derived, not a per-task `blocked`: the scheduler skips a not-ready project's tasks and starts them by itself once it is ready (decided with the user: option A). Requirements declared per playbook or phase come later and only add items to `missing`.
- `project-not-ready` replaces `not-ready-to-run` (decided with the user). It is breaking for scripts that match the old code.
- `add` stays allowed; `plan` (before the worktree), `build` and `run` refuse.
- New types: `Readiness`, `DeclaredProgram`, `ReadinessChecker` (and its Api), the port `ProgramFinder` (`PathProgramFinder`, `FakeProgramFinder`), `GhLoginCache`, `ReadinessView`, `TaskError::ProjectNotReady`. Changed: `TaskRunner`, `TaskPlanner`, `PlanReviewer`, `Ports`, `Services`, `ProjectView`, `ProjectBoardView`, `InitView`, `TaskView` (+`problem`), the `Scheduler`. App: `Readiness` and `Task.problem`, need `not-ready`, `ProjectNotReady`.
- API: `readiness` on `GET /projects`, `GET /tasks` and the `init` reply; `problem` on every task view; `changed` with `task: null` when readiness flips. No stored file changes.
- Out of scope: checking that `claude` is logged in, `requires:` per playbook, `init --profile`, programs after the first one in a command (`a && b`).
- Assumptions:
  - `gh auth status` is cached for 60 s in `MachineWiring`, shared by every project; failures are cached too.
  - Everything else is checked afresh on each ask; a board read checks every project.
  - The task's `problem` is filled in by the server from the scheduler's memory; the core leaves it null.
  - A run refused as `project-not-ready` records no problem.
  - A declared command whose first word opens a subshell or group (`(`, `{`) or is expanded by the shell (`$`, leading `~`) is skipped, not expanded: it fails open, never reported missing.
  - `gh auth status` runs from the system temp folder, so a project whose repository is gone does not spoil the shared answer.
- Risk: a board read costs one `gh auth status` per minute, plus a PATH lookup for each declared program and one file read for each playbook, per project.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Readiness types
---
classDiagram
  class ReadinessChecker {
    +check() Readiness
    +ensure_ready() void
  }
  class Readiness {
    +missing() Vec~String~
    +is_ready() bool
  }
  class ProgramFinder {
    <<port>>
    +finds(program, from) bool
    +search_path() String
  }
  class FactoryConfig {
    +declared_programs() Vec~DeclaredProgram~
  }
  class DeclaredProgram
  class GithubPullRequestRepository {
    +check() via GhLoginCache
  }
  class TaskRunner
  class TaskPlanner
  class PlanReviewer
  class ReadinessView
  ReadinessChecker --> ProgramFinder
  ReadinessChecker --> FactoryConfig
  ReadinessChecker --> GithubPullRequestRepository
  ReadinessChecker --> Readiness
  FactoryConfig --> DeclaredProgram
  TaskRunner --> ReadinessChecker
  TaskPlanner --> ReadinessChecker
  PlanReviewer --> ReadinessChecker
  ReadinessView ..> Readiness
  class ReadinessChecker:::new
  class Readiness:::new
  class ProgramFinder:::new
  class DeclaredProgram:::new
  class ReadinessView:::new
  class FactoryConfig:::changed
  class GithubPullRequestRepository:::changed
  class TaskRunner:::changed
  class TaskPlanner:::changed
  class PlanReviewer:::changed
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
```

```mermaid
---
title: plan in a project that is not ready
---
sequenceDiagram
  box rgb(212,245,212) New
    participant RC as ReadinessChecker
  end
  box rgb(255,241,194) Changed
    participant TP as TaskPlanner
  end
  box Unchanged
    participant API as Api
    participant WT as WorktreeRepository
  end
  API->>TP: plan(slug)
  TP->>TP: find(slug).plan(now)  (illegal-move first)
  TP->>RC: ensure_ready()
  alt not ready
    RC-->>TP: Err(ProjectNotReady{project, missing})
    TP-->>API: Err (no worktree)
  else ready
    TP->>WT: create(worktree)
    TP-->>API: Ok(task)
  end
```

```mermaid
---
title: Scheduler pass
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant S as Scheduler
    participant Q as Api ListAll
  end
  box Unchanged
    participant E as EventBus
  end
  S->>Q: query(ListAll)
  Q-->>S: projects with readiness, tasks
  S->>S: note_readiness(board)
  alt readiness differs from last pass
    S->>E: publish(changed, project, task: null)
  end
  S->>S: queue: problem = own or not-ready message
  S->>S: start tasks with no problem
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/project/readiness.rs
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Readiness { missing: Vec<String> }
impl Readiness {
    pub fn new(missing: Vec<String>) -> Self;
    pub fn is_ready(&self) -> bool;
    pub fn missing(&self) -> &[String];
}
```

```rust
// crates/factory-core/src/domain/config/declared_program.rs
/// The program a declared check or command runs first, and the first declaration that uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredProgram { pub program: String, pub used_by: String } // used_by: "the build command", "the planning check 'plan validates'"

// crates/factory-core/src/domain/config/factory_config.rs
impl FactoryConfig {
    /// Deduplicated, in written order; builtins/keywords, subshells/groups and words the shell expands skipped.
    pub fn declared_programs(&self) -> Vec<DeclaredProgram>;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/path_program_finder.rs
pub trait ProgramFinder: Send + Sync {
    /// A bare name on PATH; a path with `/`: absolute as is, relative from `from`.
    fn finds(&self, program: &str, from: &Path) -> bool;
    /// The PATH searched, for messages.
    fn search_path(&self) -> String;
}
pub struct PathProgramFinder;
#[cfg(any(test, feature = "test-support"))]
pub struct FakeProgramFinder { missing: HashSet<String>, path: String }
impl FakeProgramFinder { pub fn all() -> Self; pub fn without(programs: &[&str]) -> Self; }
```

```rust
// crates/factory-core/src/infrastructure/repositories/github_pull_request_repository.rs
#[derive(Clone, Default)]
pub struct GhLoginCache { /* Arc<Mutex<Option<(Instant, Result<(), String>)>>> */ }
impl GhLoginCache { pub const TTL: Duration = Duration::from_secs(60); }
impl GithubPullRequestRepository {
    pub fn with_login_cache(self, cache: GhLoginCache) -> Self; // check() reuses a result younger than TTL
}
```

```rust
// crates/factory-core/src/domain/services/readiness_checker.rs
#[derive(Clone)]
pub struct ReadinessChecker {
    project: String,
    root: PathBuf,
    configs: Arc<dyn ConfigRepository>,
    playbooks: PlaybookFinder,
    agents: Arc<dyn AgentRunner>,
    pull_requests: Arc<dyn PullRequestRepository>,
    programs: Arc<dyn ProgramFinder>,
}
impl ReadinessChecker {
    #[allow(clippy::too_many_arguments)]
    pub fn new(project: String, root: PathBuf, configs: Arc<dyn ConfigRepository>, playbooks: PlaybookFinder,
               agents: Arc<dyn AgentRunner>, pull_requests: Arc<dyn PullRequestRepository>,
               programs: Arc<dyn ProgramFinder>) -> Self;
}
pub trait ReadinessCheckerApi: Send + Sync {
    /// git, agent command, gh, config values, declared programs, playbooks of every agent phase, in that order.
    fn check(&self) -> Result<Readiness, TaskError>;
    /// `ProjectNotReady` unless `check` finds nothing missing.
    fn ensure_ready(&self) -> Result<(), TaskError>;
}
```

```rust
// crates/factory-core/src/domain/task/errors.rs  (NotReadyToRun removed)
#[error("project '{project}' is not ready: {missing}")]
ProjectNotReady { project: String, missing: String }, // code "project-not-ready"
```

```rust
// crates/factory-core/src/domain/services/task_planner.rs
impl TaskPlanner { pub fn new(tasks, configs, worktrees, readiness: ReadinessChecker, clock) -> Self; }
// crates/factory-core/src/domain/services/plan_reviewer.rs
impl PlanReviewer { pub fn new(tasks, readiness: ReadinessChecker, clock) -> Self; }
// crates/factory-core/src/domain/services/task_runner.rs  (pull_requests, timeout_check, missing_playbooks removed)
impl TaskRunner { pub fn new(tasks, configs, playbooks, advancer, agents, readiness: ReadinessChecker, locks, paths, clock) -> Self; }
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Ports { /* … */ pub programs: Arc<dyn ProgramFinder> }
pub struct Services { /* … */ pub readiness: ReadinessChecker }
pub struct MachineWiring { agents: AgentHost, gh_login: GhLoginCache }
```

```rust
// crates/factory-core/src/views/readiness_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadinessView { pub ready: bool, pub missing: Vec<String> }
impl From<Readiness> for ReadinessView {}
impl ReadinessView { pub fn unknown(error: &TaskError) -> Self; } // ready: false, missing: ["could not check readiness: <error>"]

// crates/factory-core/src/views/project_view.rs
pub struct ProjectView { pub name: String, pub repository: String, pub readiness: ReadinessView }
impl ProjectView { pub fn new(project: Project, readiness: ReadinessView) -> Self; }
// crates/factory-core/src/views/project_board_view.rs
pub struct ProjectBoardView { pub name, pub repository, pub readiness: ReadinessView, pub tasks, pub error }
impl ProjectBoardView { pub fn new(project: Project, readiness: ReadinessView, tasks: Result<Vec<TaskSummary>, TaskError>) -> Self; }
// crates/factory-core/src/views/init_view.rs
pub struct InitView { pub created, pub base_branch, pub config_file, pub readiness: ReadinessView }
impl InitView { pub fn new(initialisation: Initialisation, readiness: ReadinessView, paths: &FactoryPaths) -> Self; }
// crates/factory-core/src/views/task_view.rs
pub struct TaskView { /* … */ pub problem: Option<String> } // always serialised; "problem:" line in Display when set
```

```rust
// crates/factory-core/src/api/mod.rs
impl Api { fn readiness_of(&self, project: &Project) -> ReadinessView; } // open_project + check, or unknown
// crates/factory-core/src/api/queries.rs
pub(super) fn projects(projects: &ProjectFinder, readiness_of: impl Fn(&Project) -> ReadinessView) -> Result<ProjectListView, ApiError>;
pub(super) fn list_all(projects: &ProjectFinder, lister_for: impl Fn(&Project) -> TaskLister,
                       readiness_of: impl Fn(&Project) -> ReadinessView, project: Option<&str>, waiting: bool)
    -> Result<ProjectBoardListView, ApiError>;
```

```rust
// crates/factory-server/src/scheduler/mod.rs
struct State { /* … */ readiness: HashMap<String, ReadinessView> }
impl Scheduler {
    /// The task views of a reply with the problem the scheduler recorded for each.
    pub fn with_problems(&self, project: &str, reply: Reply) -> Reply; // Task, Tasks and Board replies
    fn note_readiness(&self, board: &ProjectBoardListView); // publishes changed (task: None) on a difference, not on first sight
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface Readiness { ready: boolean; missing: string[] }
export interface Task { /* … */ problem: string | null }
export interface ProjectBoard { /* … */ readiness: Readiness }

// apps/desktop/src/board/task-text.ts
export type Need = /* … */ | "not-ready";
export function needOf(task: Task, readiness: Readiness): Need;
export function statusOf(task: Task, readiness: Readiness): { text: string; tone: Tone };
export function waitingSentence(task: Task, readiness: Readiness): string;
// isWaitingOnYou(task) unchanged in signature: agent-idle and not-ready both wait on the human

// apps/desktop/src/board/ProjectNotReady.tsx
export function ProjectNotReady({ readiness }: { readiness: Readiness }): JSX.Element | null;

// apps/desktop/src/task/TaskScreen.tsx  (prop `tasks` becomes `project`)
interface Props { slug: string; project: ProjectBoard }
// apps/desktop/src/task/TaskAside.tsx
export function TaskAside({ detail, readiness, onDone }: { detail: TaskDetail; readiness: Readiness; onDone(): void });
// apps/desktop/src/board/TaskCard.tsx
export function TaskCard({ task, readiness }: { task: Task; readiness: Readiness });
```

## Call Stack

**plan / build**
- `api::commands::execute(Command::Plan)` → `TaskPlanner::plan(slug)` → `finder.find(slug)?.plan(now)?` (illegal-move first) → `readiness.ensure_ready()?` → `worktrees.create` → `tasks.save`
- `PlanReviewer::build(slug)` → `finder.find(slug)?.build(now)?` → `readiness.ensure_ready()?` → `tasks.save`

**run (scheduler or by name)**
- `Scheduler::run_task` → `TaskRunner::run(slug, observer)` → `task.waits_on_agent()` → `readiness.ensure_ready()?` (replaces `ensure_ready(task)`) → phases as today
- `Scheduler::drive` → on `Err` → `remember_problem` returns early for `project-not-ready`, `already-running` or stopping

**readiness check**
- `ReadinessChecker::check()`:
  1. `configs.find()?` (`NotInitialised` if none);
  2. `programs.finds("git", root)`;
  3. `agents.check()`;
  4. `pull_requests.check()` (cached by `GhLoginCache`);
  5. `config.agent.check_timeout()`;
  6. `config.declared_programs()` → each `programs.finds(program, root)` → "`<p>`, run by <used_by>, was not found in the factory server's PATH (<search_path>)";
  7. `Phase::ALL.filter(has_playbook)` → `playbooks.find(phase).err()`.

  The result is `Readiness::new(missing)`.

**reads**
- `Api::query(Query::Projects)` → `queries::projects(&finder, |p| self.readiness_of(p))`
- `Api::query(Query::ListAll)` → `queries::list_all(…, |p| self.readiness_of(p), …)`
- `commands::init` → `initialiser.initialise()` → `services.readiness.check()` → `InitView::new(init, readiness, paths)`
- HTTP `projects::board`, `tasks::list`, `tasks::status` → `factory.query` → `scheduler.with_problems(project, reply)`

**scheduler pass**
- `Scheduler::schedule` → `queue()`:
  1. `api.query(ListAll)` → board;
  2. `note_readiness(&board)` → for each project whose `ReadinessView` differs from `state.readiness[name]` (when one is known) → `events.publish(Event { project, task: None, kind: Changed })`; store the new one;
  3. `QueuedTaskView.problem = stored.or(not_ready_message(project))`.

  Then `filter(problem.is_none())` → `admit` → `start_unattended`.

**app**
- `App` → `Board({ projects, project })` → `ProjectNotReady({ readiness })`, `WaitingStrip` (`needOf(task, project.readiness)`), `TaskCard({ task, readiness })` (`Start planning` disabled when `!readiness.ready`)
- `App` → `TaskScreen({ slug, project })` → `TaskAside({ detail, readiness: project.readiness })`

## Test Plan

**Behaviour: core (`crates/factory-core/src/domain/services/readiness_checker.rs`, `api/tests.rs`, `domain/config/factory_config.rs`)**
1. `it_should_find_a_project_ready_when_nothing_is_missing`: fake ports and all 4 playbooks; `check()` has empty `missing`.
2. `it_should_list_every_undeclared_playbook_in_phase_order`: a fresh `init` config; `missing` = the 4 "no playbook declared" sentences.
3. `it_should_list_what_is_missing_in_readiness_order`: missing git, agent, gh, timeout 0, `cargo` and one playbook; exact order and sentences.
4. `it_should_take_the_program_a_command_runs_first`: `declared_programs` skips `!` and `FOO=1`, dedupes `cargo build`/`cargo test` naming "the build command".
5. `it_should_not_look_up_shell_builtins`: `cd web && npm test` gives no program.
6. `it_should_name_the_check_that_needs_a_missing_program`: a planning check `openspec …` with `openspec` missing → "`openspec`, run by the planning check 'plan validates', was not found in the factory server's PATH (<path>)".
7. `it_should_refuse_to_plan_in_a_project_that_is_not_ready`: `project-not-ready` "project '<p>' is not ready: …", task still in backlog, no worktree created.
8. `it_should_refuse_to_plan_a_task_not_in_backlog_before_checking_readiness`: a building task in a project that is not ready → `illegal-move`.
9. `it_should_refuse_to_build_in_a_project_that_is_not_ready`: the task stays in `ready-to-build`.
10. `it_should_add_a_task_in_a_project_that_is_not_ready`: `add` succeeds.
11. `it_should_refuse_to_run_when_an_earlier_phase_has_no_playbook`: a publishing task, planning has no playbook → `project-not-ready`, no agent started (replaces the `not-ready-to-run` tests in `task_runner.rs`).
12. `it_should_report_readiness_after_init`: `init` reply has `readiness.ready: false` and the 4 playbooks; the text shows "not ready to run tasks yet:" lines.
13. `it_should_list_projects_with_their_readiness`: `projects` JSON and text ("  not ready:" lines).
14. `it_should_list_every_project_with_its_readiness`: `list --all` entries carry `readiness`; the text shows "not ready: …".
15. `it_should_show_the_problem_line_in_the_task_status`: `TaskView` with `problem` set prints "problem: …"; `problem` is serialised as null when unset.

**Behaviour: server (`crates/factory-server/src/scheduler/tests.rs`, `http/tests.rs`)**
16. `it_should_not_start_tasks_of_a_project_that_is_not_ready`: two projects; only the ready one's task starts; the other's task file is unchanged.
17. `it_should_start_a_task_once_its_project_becomes_ready`: create the missing playbook; the next pass starts it with no `run`/`resume`.
18. `it_should_show_why_a_task_of_a_project_that_is_not_ready_waits`: its queue entry `problem` is the `project-not-ready` message.
19. `it_should_record_no_problem_when_a_run_finds_its_project_not_ready`.
20. `it_should_refuse_to_run_a_task_of_a_project_that_is_not_ready`: `POST …/run` → 409 `project-not-ready`.
21. `it_should_announce_a_change_of_readiness`: playbooks added → `changed` with `task: null`; no event on the first pass, and none while unchanged.
22. `it_should_carry_the_recorded_problem_in_task_views`: after a problem is recorded, `GET …/tasks/{t}` and `GET /tasks` carry `problem`.
23. `it_should_answer_project_not_ready_with_409`: `POST …/plan` in a project that is not ready.

**Behaviour: app (`apps/desktop/src/board/*.test.*`, `task/*.test.tsx`)**
24. `it("should need the project to be ready when an agent's move has no agent")`: `needOf` gives `not-ready`, and `agent-idle` when ready.
25. `it("should say the project is not ready in the status line")`.
26. `it("should say the problem of an idle task in its status line")`.
27. `it("should show what is missing above the board of a project that is not ready")`.
28. `it("should not show the notice for a ready project")`.
29. `it("should disable Start planning in a project that is not ready")`: no `plan` call on click.
30. `it("should offer no Start agent on a waiting card when the project is not ready")`: the sentence is "It is ready for planning, and no agent starts until the project is ready."
31. `it("should say the last run's problem on an idle waiting card")`.
32. `it("should show the missing items beside a task of a project that is not ready")`: TaskAside, no "Start agent".
33. `it("should show the problem beside an idle task")`: TaskAside.

**Infrastructure: `PathProgramFinder` (`path_program_finder.rs`)**
34. `it_should_find_a_program_on_the_path`: `sh` is found, `no-such-program-xyz` is not.
35. `it_should_find_a_relative_script_from_the_repository`: `./check.sh` in a temp dir is found from it, not from elsewhere.

**Infrastructure: `GithubPullRequestRepository` with `GhLoginCache`**
36. `it_should_reuse_the_gh_login_check_within_a_minute`: a fake `gh` script counting its calls; two `check()`s within the TTL make one call.
37. `it_should_check_that_gh_is_logged_in_if_the_repository_is_gone`: the repository folder removed, a logged-in `gh` → `check()` is `Ok`.

**Behaviour: core, shell words (`domain/config/factory_config.rs`)**
38. `it_should_not_look_up_shell_syntax`: `(cd web && npm run lint)`, `{ cargo fmt --check; }`, `: placeholder`, `[[ -f x ]]`, `command -v jq` and `exit 0` give no program.
39. `it_should_not_look_up_a_program_the_shell_expands`: `~/bin/x run`, `$HOME/bin/x`, `${TOOLS}/x` and `$CARGO test` give no program.
