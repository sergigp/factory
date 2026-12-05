## Review

- Change shown below every panel in a "Change" section, not a third "Change" tab: it is visible without a click, as the overview already did.
- Build progress computed by the server into the task JSON (`plan_progress`), not by the board fetching each building task's plan: one request, and `factory list --json` gets it too.
- Progress counts the checkboxes of `tasks.md` at the plan folder's root (the file the building gate already checks), only for tasks in building.
- Live updates by reading again every 5 s while an agent builds (board) or runs the task (task screen), not a file watcher on worktrees: no new dependency, no server change.
- File order (proposal, design, tasks, rest by path) decided in the app, not the server: it is how the change is read, and `factory plan` keeps its order.
- New types: `PlanProgress`, `PlanFile`, port `PlanRepository` (`FilePlanRepository`), `PlanProgressView`; changed: `TaskSummary`, `TaskLister::new`, `TaskView`; app `PlanProgress`, `Task.plan_progress`.
- API: every task JSON gains `plan_progress` (additive). Storage: none.
- Readability quick wins (assumed): progress in the `tasks.md` tab label, ticked tasks muted and struck through, heading sizes by level with a rule above `h2`, chosen file kept across reads.
- Out of scope: `factory status`/`list` text output, progress outside building, other plan formats than checkboxes in `tasks.md`.
- Risk: polling `/tasks` every 5 s re-checks every project's readiness while an agent builds; accepted, it only runs while a build runs.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types of the build progress
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class PlanProgress { done; total; of(task_list) }
  class PlanFile { path; content }
  class PlanRepository { <<trait>> find(task, path) }
  class FilePlanRepository { configs }
  class TaskLister { plans }
  class TaskSummary { plan_progress }
  class TaskView { plan_progress }
  class PlanProgressView { done; total }
  class ConfigRepository { <<trait>> }
  FilePlanRepository ..|> PlanRepository
  FilePlanRepository --> ConfigRepository
  PlanRepository --> PlanFile
  TaskLister --> PlanRepository
  TaskLister --> PlanProgress
  TaskSummary --> PlanProgress
  TaskView --> PlanProgressView
  class PlanProgress:::new
  class PlanFile:::new
  class PlanRepository:::new
  class FilePlanRepository:::new
  class PlanProgressView:::new
  class TaskLister:::changed
  class TaskSummary:::changed
  class TaskView:::changed
```

```mermaid
---
title: The board reads a building task's progress
---
sequenceDiagram
  box rgb(212,245,212) New
    participant PR as FilePlanRepository
    participant PP as PlanProgress
  end
  box rgb(255,241,194) Changed
    participant UB as useBoard
    participant TL as TaskLister
    participant TC as TaskCard
  end
  box Unchanged
    participant API as GET /api/v1/tasks
    participant FS as text_files
  end
  UB->>API: board()
  API->>TL: list()
  loop each task
    alt phase is building
      TL->>PR: find(task, "tasks.md")
      PR->>FS: read_within(worktree, worktree/plan/tasks.md)
      FS-->>PR: files (none if missing or outside)
      PR-->>TL: Option<PlanFile>
      TL->>PP: of(content)
      PP-->>TL: Option<PlanProgress>
    end
  end
  TL-->>API: TaskSummary { plan_progress }
  API-->>UB: tasks with plan_progress
  UB->>TC: task
  alt any task building with agent running
    UB->>UB: read again in 5 s
  end
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/plan_progress.rs
/// How many of a plan's checklist tasks are done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanProgress {
    pub done: usize,
    pub total: usize,
}

impl PlanProgress {
    /// Counts lines `- [ ]`, `- [x]`, `- [X]` (or `*`), after optional
    /// indentation. None when the list has no checkbox line.
    pub fn of(task_list: &str) -> Option<Self>;
}
```

```rust
// crates/factory-core/src/domain/task/plan_file.rs
/// A file of a task's plan, by its path relative to the plan folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFile {
    pub path: String,
    pub content: String,
}
```

```rust
// crates/factory-core/src/domain/task/task_summary.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSummary {
    pub task: Task,
    pub agent_running: bool,
    pub agent_started_at: Option<DateTime<Utc>>,
    pub open_questions: usize,
    pub findings_awaiting_decision: usize,
    /// The checklist of the plan's `tasks.md`; only for a task in building.
    pub plan_progress: Option<PlanProgress>,
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_plan_repository.rs
pub trait PlanRepository: Send + Sync {
    /// The file at `path` in the task's plan folder. None when the task has
    /// no worktree, the project names no plan folder, or the file is
    /// missing or lies outside the worktree.
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
}

pub struct FilePlanRepository {
    configs: Arc<dyn ConfigRepository>,
}

impl FilePlanRepository {
    pub fn new(configs: Arc<dyn ConfigRepository>) -> Self;
}

impl PlanRepository for FilePlanRepository {
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
}
```

```rust
// crates/factory-core/src/domain/services/task_lister.rs
/// The plan file whose checklist is a build's progress.
const TASK_LIST: &str = "tasks.md";

pub struct TaskLister {
    finder: TaskFinder,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    plans: Arc<dyn PlanRepository>,
    locks: TaskLocks,
}

impl TaskLister {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        plans: Arc<dyn PlanRepository>,
        locks: TaskLocks,
    ) -> Self;
}

impl TaskLister {
    fn plan_progress(&self, task: &Task) -> Result<Option<PlanProgress>, TaskError>;
}
```

```rust
// crates/factory-core/src/views/plan_progress_view.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanProgressView {
    pub done: usize,
    pub total: usize,
}

impl From<PlanProgress> for PlanProgressView;
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields …
    /// Checklist tasks done in the plan's `tasks.md`; null unless building.
    #[serde(default)]
    pub plan_progress: Option<PlanProgressView>,
}
```

```rust
// crates/factory-core/src/wiring.rs and crates/factory-core/src/test_support.rs
// Services::lister, wiring::task_lister(paths) and test_support::task_lister
// pass Arc::new(FilePlanRepository::new(Arc::new(TomlConfigRepository::new(paths))))
```

```ts
// apps/desktop/src/api/factory.ts
/** How many checklist tasks of a building task's plan are done. */
export interface PlanProgress {
  done: number;
  total: number;
}

export interface Task {
  // … existing fields …
  /** Null unless building; absent from a server older than the field. */
  plan_progress?: PlanProgress | null;
}
```

```ts
// apps/desktop/src/task/plan-files.ts
/** proposal.md, design.md, tasks.md, then the rest by path; paths compared
 * without the plan folder prefix `folder`. */
export function planFilesInOrder(files: PlanFile[], folder: string | null): PlanFile[];
/** A file's path without the plan folder prefix. */
export function planFileName(path: string, folder: string | null): string;
/** Its tab label: the name, plus " · <done>/<total>" for a tasks.md with checkboxes. */
export function planFileLabel(file: PlanFile, folder: string | null): string;
/** Same rule as the server's PlanProgress. */
export function taskListProgress(markdown: string): PlanProgress | undefined;
```

```ts
// apps/desktop/src/board/task-text.ts
/** "<done> of <total> tasks done". */
export function buildProgressText(progress: PlanProgress): string;
/** Whether any task of the board is in building with an agent running. */
export function anyAgentBuilding(projects: ProjectBoard[]): boolean;
```

```ts
// apps/desktop/src/app/useBoard.ts
/** How often a watched read is repeated. */
export const WATCH_EVERY_MS = 5_000;
// useBoard(): useFactory(readBoard, anyAgentBuilding)
// useTaskDetail(project, slug): useFactory(read, (detail) => detail.task.agent_running)
function useFactory<T>(read: () => Promise<T>, watchWhile?: (value: T) => boolean): Loaded<T>;
```

```tsx
// apps/desktop/src/board/TaskCard.tsx
/** "<done> of <total> tasks done" and a <progress> named "Build progress". */
function BuildProgress({ progress }: { progress: PlanProgress }): JSX.Element;
```

```tsx
// apps/desktop/src/task/TaskScreen.tsx
/** "Change" section under every panel but the plan viewer. Rendered outside
 * TaskMain's keyed subtree so the chosen file survives a change of need. */
function Change({ detail }: { detail: TaskDetail }): JSX.Element;
```

```ts
// apps/desktop/src/api/fake-factory.ts
// board(): a building task's plan_progress = taskListProgress(its tasks.md) ?? null; null otherwise
```

`apps/desktop/src/App.css`: `.markdown li:has(> input:checked)` muted and line-through; `.markdown h1` 20px, `h2` 17px with `border-top` and padding, `h3` 15px, `h4` 14px; `.card progress` full width, thin.

## Call Stack

Board progress:
1. `Board` → `useBoard()` → `useFactory(readBoard, anyAgentBuilding)` → `factory.board()` → `GET /api/v1/tasks`.
2. `projects::board` → `Api::query(ListAll)` → `queries::list_all(projects, |p| wiring::task_lister(paths), …)` → `TaskLister::list()` → `summarise(task)`.
3. `summarise` → `self.plan_progress(&task)`: `Phase::Building` only → `self.plans.find(&task, TASK_LIST)?` → `FilePlanRepository::find` → `configs.find()?` → `config.plan_path(&task.slug)` → `text_files::read_within(worktree, worktree.join(plan).join(path))` → first file → `PlanFile`.
4. `.and_then(|file| PlanProgress::of(&file.content))` → `TaskSummary { plan_progress, .. }` → `TaskView::from` → `PlanProgressView::from`.
5. `useFactory`: after each load, if `watchWhile(value)` → `setTimeout(load, WATCH_EVERY_MS)`; cleared on unmount, on a new read, or when `watchWhile` turns false.
6. `PhaseColumn` → `TaskCard` → `task.phase === "building" && task.plan_progress` → `BuildProgress({ progress })` → `buildProgressText(progress)`.

Change on the task screen:
1. `TaskScreen` → `useTaskDetail(project, slug)` → `useFactory(read, (d) => d.task.agent_running)`.
2. `TaskMain` (keyed by need) → panel; then, if need ≠ "plan", `Change({ detail })` → `<section aria-label="Change"><h2>Change</h2><PlanViewer task files /></section>`.
3. `Overview` no longer renders `PlanViewer`.
4. `PlanViewer({ task, files })` → `planFilesInOrder(files, task.plan)` → selected = state path if still present, else first → tabs labelled `planFileLabel(file, task.plan)` → `taskListProgress(markdown)` for `tasks.md`.

## Test Plan

1. Through the entry point

   Rust, `crates/factory-core/src/api/tests.rs`:
   - `it_should_show_the_build_progress_of_a_building_task`: `Query::List`; building task, worktree with `openspec/changes/add-due-dates/tasks.md` of 5 boxes, 2 ticked → `plan_progress: Some(PlanProgressView { done: 2, total: 5 })`.
   - `it_should_show_the_build_progress_on_the_board`: `Query::ListAll` over an initialised project with the same task → its `TaskView` has the progress.
   - `it_should_show_no_build_progress_if_the_task_is_not_building`: ready-to-build task with the same `tasks.md` → `plan_progress: None`.
   - `it_should_show_no_build_progress_if_the_plan_has_no_task_list`: building task, plan folder with only `proposal.md` → `None`.
   - `it_should_show_no_build_progress_if_the_task_list_leaves_the_worktree` (unix): plan folder a symlink outside the worktree holding a `tasks.md` → `None`.

   Frontend:
   - `board/TaskCard.test.tsx` `it("should show the build progress of a building task")`: `plan_progress {2,5}` → text "2 of 5 tasks done" and progressbar "Build progress" with value 2, max 5.
   - `board/TaskCard.test.tsx` `it("should show no build progress if none is known")`: building, `plan_progress: null` → no text, no progressbar.
   - `task/PlanViewer.test.tsx` `it("should list the plan's files in reading order")`: files given alphabetically → tabs proposal, design, tasks, specs/a, specs/b; proposal selected.
   - `task/PlanViewer.test.tsx` `it("should start on the task list if the plan has no proposal")`: tasks.md + notes.md → tasks.md first and selected.
   - `task/PlanViewer.test.tsx` `it("should show the task list's progress in its tab")`: tasks.md 3/8 → tab "tasks.md · 3/8".
   - `task/PlanViewer.test.tsx` `it("should keep the file chosen when the plan is read again")`: choose tasks.md, rerender with new contents → tasks.md still selected, new content shown.
   - `task/TaskScreen.test.tsx` `it("should show the change below the questions")`: planning task with open questions and plan files → questions panel and region "Change" with its tabs.
   - `task/TaskScreen.test.tsx` `it("should show the change below the findings")`.
   - `task/TaskScreen.test.tsx` `it("should show the change below the checks")`.
   - `task/TaskScreen.test.tsx` `it("should say a backlog task has no plan files yet")`: region "Change" says "This task has no plan files yet.".
   - `task/TaskScreen.test.tsx` `it("should keep the file chosen when the task's need changes")`: findings task, choose design.md, findings decided by the fake → overview with design.md still selected.
   - `api/fake-factory.test.ts` `it("should give a building task its progress from its task list")`.

3. Below the entry point

   Rust, `crates/factory-core/src/domain/task/plan_progress.rs`:
   - `it_should_count_ticked_and_open_checkboxes`: 5 lines, 2 `[x]` → `Some({2,5})`.
   - `it_should_count_nested_and_starred_checkboxes`: `- [x]`, `  * [X]`, `  - [ ]`, `[x] d` → `Some({2,3})`.
   - `it_should_have_no_progress_without_checkboxes`: headings and bullets only → `None`.

   Frontend:
   - `task/plan-files.test.ts` `it("should put proposal, design and tasks first, then the rest by path")`.
   - `task/plan-files.test.ts` `it("should order files whose paths carry the plan folder")`.
   - `task/plan-files.test.ts` `it("should count ticked and open checkboxes")`: `taskListProgress` → `{ done: 2, total: 5 }`, nested and starred boxes counted as in Rust.
   - `task/plan-files.test.ts` `it("should have no progress without checkboxes")`: `undefined`.
   - `app/useBoard.test.ts` `it("should read the board again every 5 seconds while an agent builds")` (fake timers).
   - `app/useBoard.test.ts` `it("should stop reading the board on a timer once no agent builds")`.
   - `app/useBoard.test.ts` `it("should read a task again every 5 seconds while its agent runs")`.

4. End to end, `e2e-tests/`
   - `tests/build-progress.spec.js` `'the board and the task follow a build as it ticks its tasks'`: fake agent plans with `plan-with-tasks` (proposal, design, tasks.md of 3 boxes, in plan/<slug>/), build `tick-and-hold` ticks one box, commits, holds; card shows "1 of 3 tasks done"; task screen Change tabs read proposal.md, design.md, "tasks.md · 1/3"; release → ticks the rest and reports done.
   - `tests/findings.spec.js`: step added to the existing flow — the task waiting on findings shows the region "Change" with its plan's tabs below the findings.
