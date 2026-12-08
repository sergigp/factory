## Review

- Brings the task screen to the four designs and keeps a merged task's plan: opening #31, merged yesterday, shows the board's top bar (Board current), "‹ Board / #31", the closed card "✓ Merged · 7 Dec 16:30 · squashed into main · worktree and branch removed" with Open PR, and Tasks "12 of 12" read from `openspec/changes/archive/2026-12-07-board-polish/` on main.
- Decided: route and its switch in a Route document under Decisions (Q1); no Actions on closed/cancelled tasks, "Copy into a new task", "Remove record" and `copyOfTask` dropped (Q2); no files-changed figure, no server change for it (Q3).
- The archived plan comes from `GET …/plan` (new optional `source: {folder, branch?}`), not a new route; worktree archive via `PlanRepository::find_archived`, base/task branch via a new git port `CommittedPlanRepository`, run only for closed/cancelled tasks without a worktree; when no local reference has it, it fetches `origin <base>` and looks again (a merge the main checkout has not fetched), not a fetch on every read nor a copy kept before the branch is deleted; a failing git read or fetch gives no plan, not an error, so the screen still opens.
- "into <branch>" is the plan's source branch, not a new base-branch field the UI lacks.
- "branch kept" comes from a new task field `kept_branch` (the slug when the task was cancelled from a phase with a worktree, read from its history), not from `branch`, which the server only sends while a worktree exists.
- Spacing with no token gets named `:root` tokens (`--space-page-x`, `--space-page-bottom`, `--space-doc-x`, `--space-card-y`, `--space-head`, `--text-faint`, `--font-size-title`), and the token test accepts any `--space-*` name, not only `--space-<digit>`.
- New/changed types: Rust `Plan`, `PlanSource`, `CommittedPlanRepository`, `PlanRepository::find_archived`, `PlanFinderApi::find`, `PlanView.source`, `Ports.committed_plans`, `Task::kept_branch`, `TaskView.kept_branch`; TS `Task.kept_branch`, `PlanSource`, `TaskDetail.plan_source`, `DocumentRow`, `PhaseTime`, `TaskScreen` props, `ClosedCard`, `RouteDocument`, `TaskActions`, `TaskBreadcrumb`. Storage and CLI: none.
- Out of scope: board, archive, New task dialog, other document contents, `factory plan`'s CLI output.
- Assumptions: "‹ Archive / #n" from the Archive; no side PR card on ended tasks; ended tasks list only phases reached; every cancel is "by you"; placeholders are greyed non-selectable rows; "Open on GitHub" is `<repo>/blob/<branch>/<folder>/<file>` from the PR URL; the backlog shows the document list, as its design does.
- Risks: a closed task whose plan is nowhere costs one `git fetch` per detail read (ended tasks are not polled); 2–4 `git` calls per read of a closed task's detail; Playwright's "Board" matches "‹ Board" too, so e2e scopes to the Screens navigation.
- Decided while building: the side's Activity shows phase labels for the factory's `done` moves; other moves keep their sentence ("You approved the plan"), as the designs do.
- Decided while building: `asideStatus` takes a `merged` flag, so the side and the closed card agree on a merge.
- Decided while building: "Open on GitHub" lives in `PlanDocument.tsx` and "Open in VS Code" in `OpenWorktree.tsx`, so no new module calls the system's opener (the lint rule landed after planning).
- Decided while building: the current Board tab now goes to the board (it did nothing, which on the task screen left the tab dead); Checks stays listed on an ended task that has gate rounds; Sessions and logs is left out only for a task never started.
- Decided in verification: the design now says `asideStatus` takes `merged`, the task-branch read needs no `git rev-parse` (a missing branch lists nothing), and "Open on GitHub" is a link through `openingOutside`, as the code does.
- Left as is: `NewTaskDialog`'s `copy` input has no caller now (the dialog is out of scope). The running design's "Stop agent" button does not exist in the app and was not added.
- Revised after verification: F1 (a just-merged task's plan read as "not found" without a fetch) and F2 (a cancelled task never said "branch kept") are the two items above on the fetch and `kept_branch`.
- Decided while building: after rebasing on #68, one spec scenario says "Done recently", not "Done today" (the board section was renamed; behaviour unchanged).
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Reading a task's plan
---
classDiagram
  class PlanFinder {
    +find(slug) Plan
  }
  class Plan {
    source: PlanSource
    files: Vec~PlanFile~
  }
  class PlanSource {
    <<enum>>
    Worktree
    Folder(folder, branch)
  }
  class PlanRepository {
    <<port>>
    +list(task)
    +find(task, path)
    +find_archived(task) Option~Plan~
  }
  class CommittedPlanRepository {
    <<port>>
    +find(task) Option~Plan~
  }
  class GitCommittedPlanRepository
  class PlanView {
    slug
    files
    source: Option~PlanSourceView~
  }
  PlanFinder --> PlanRepository
  PlanFinder --> CommittedPlanRepository
  GitCommittedPlanRepository ..|> CommittedPlanRepository
  PlanFinder ..> Plan
  Plan --> PlanSource
  PlanView ..> Plan
  class PlanFinder:::changed
  class Plan:::new
  class PlanSource:::new
  class PlanRepository:::changed
  class CommittedPlanRepository:::new
  class GitCommittedPlanRepository:::new
  class PlanView:::changed
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/plan_source.rs
/// Where a task's plan was read.
pub enum PlanSource {
    /// The task's plan folder in its worktree, as it is now.
    Worktree,
    /// Another folder, relative to the repository root: the change's archive
    /// in the worktree (`branch` None), or a folder committed on `branch`.
    Folder { folder: String, branch: Option<String> },
}
```

```rust
// crates/factory-core/src/domain/task/plan.rs
/// A task's plan: its files, by path relative to the folder read, and where it was read.
pub struct Plan {
    pub source: PlanSource,
    pub files: Vec<PlanFile>,
}

impl Plan {
    /// No file, from the worktree: what a task without a plan has.
    pub fn none() -> Self;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_plan_repository.rs
pub trait PlanRepository: Send + Sync {
    fn list(&self, task: &Task) -> anyhow::Result<Vec<PlanFile>>;
    fn find(&self, task: &Task, path: &str) -> anyhow::Result<Option<PlanFile>>;
    /// The newest `archive/<date>-<slug>/` folder beside the task's plan
    /// folder in its worktree, read as `list` reads (nothing outside the
    /// worktree). None without a worktree, a plan path, or such a folder.
    fn find_archived(&self, task: &Task) -> anyhow::Result<Option<Plan>>;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/git_committed_plan_repository.rs
pub trait CommittedPlanRepository: Send + Sync {
    /// The task's change as committed in the main checkout: the newest
    /// `archive/<date>-<slug>/` beside the plan path on `origin/<base>`, else
    /// on `<base>`, else the plan path on the branch named after the task;
    /// when none has it, `git fetch origin <base>` and the archive on
    /// `origin/<base>` again. `branch` is reported without a remote prefix.
    /// None when none has it, or the project names no plan path. A ref that
    /// does not exist, or a fetch that fails, is None, not an error.
    fn find(&self, task: &Task) -> anyhow::Result<Option<Plan>>;
}

pub struct GitCommittedPlanRepository {
    configs: Arc<dyn ConfigRepository>,
    paths: FactoryPaths,
}

#[cfg(any(test, feature = "test-support"))]
pub struct InMemoryCommittedPlanRepository { /* plans by slug, failing */ }
#[cfg(any(test, feature = "test-support"))]
impl InMemoryCommittedPlanRepository {
    pub fn empty() -> Self;
    pub fn with(self, slug: &TaskSlug, plan: Plan) -> Self;
    pub fn failing() -> Self;
    /// The slugs `find` was called for, to assert no read happened.
    pub fn asked(&self) -> Vec<TaskSlug>;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The task's branch, kept by its cancel: Some(slug) when its closing
    /// entry moved it to cancelled from a phase that has a worktree.
    pub fn kept_branch(&self) -> Option<String>;
}
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_branch: Option<String>,
}
```

```rust
// crates/factory-core/src/domain/services/plan_finder.rs
pub struct PlanFinder {
    finder: TaskFinder,
    plans: Arc<dyn PlanRepository>,
    committed: Arc<dyn CommittedPlanRepository>,
}

pub trait PlanFinderApi: Send + Sync {
    /// The task's plan: its worktree plan folder, else the change's archive
    /// in the worktree, else (closed or cancelled, no worktree) the change
    /// as committed; `Plan::none()` when nothing has it or the committed
    /// read fails. Fails with `NotFound` if the task does not exist.
    fn find(&self, slug: &TaskSlug) -> Result<Plan, TaskError>;
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Ports {
    // … existing ports
    pub committed_plans: Arc<dyn CommittedPlanRepository>,
}
```

```rust
// crates/factory-core/src/views/plan_view.rs
pub struct PlanSourceView {
    pub folder: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub branch: Option<String>,
}

pub struct PlanView {
    pub slug: String,
    pub files: Vec<PlanFileView>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source: Option<PlanSourceView>,
}

impl PlanView {
    pub fn new(slug: &TaskSlug, plan: Plan) -> Self;
}
```

```ts
// apps/desktop/src/api/factory.ts
/** Where a plan read elsewhere than the worktree's plan folder was read. */
export interface PlanSource {
  folder: string;
  /** Absent when read in the worktree. */
  branch?: string;
}
export interface TaskDetail {
  // … existing fields
  /** Absent for a plan read from the worktree's plan folder, or no plan. */
  plan_source?: PlanSource;
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task {
  // … existing fields
  /** The branch a cancel kept; absent unless cancelled from a phase with a worktree. */
  kept_branch?: string;
}
```

```ts
// apps/desktop/src/api/wire/task.ts
kept_branch: absentWhenNull(z.string()),
```

```ts
// apps/desktop/src/api/wire/plan.ts
export const WirePlan = z.object({
  files: z.array(z.object({ path: z.string(), content: z.string() })),
  source: z.object({ folder: z.string(), branch: z.string().optional() }).optional(),
});
```

```tsx
// apps/desktop/src/task/TaskScreen.tsx
interface Props {
  slug: string;
  projects: ProjectBoard[];
  project: ProjectBoard;
  from?: "archive";
  onProject: (name: string) => void;
}
export function TaskScreen({ slug, projects, project, from, onProject }: Props): JSX.Element;
```

```tsx
// apps/desktop/src/task/TaskBreadcrumb.tsx
/** "‹ Board / #31" (or "‹ Archive / #31"), the back link going there. */
export function TaskBreadcrumb({ task, from }: { task: Task; from?: "archive" }): JSX.Element;
```

```tsx
// apps/desktop/src/task/ClosedCard.tsx
/** The state card of a closed or cancelled task: its outcome line, Open PR, and its figures. */
export function ClosedCard({ detail, source }: { detail: TaskDetail; source: PlanSource | undefined }): JSX.Element;
```

```ts
// apps/desktop/src/task/closed-card-text.ts
export interface ClosedOutcome {
  readonly kind: "merged" | "closed" | "cancelled";
  /** "✓ Merged", "Closed", "✕ Cancelled". */
  readonly title: string;
  /** "7 Dec 16:30 · squashed into main · worktree and branch removed", "by you · 6 Dec · branch kept". */
  readonly line: string;
}
export interface ClosedFigure {
  readonly value: string;
  readonly label: string;
}
export function closedOutcome(detail: TaskDetail, source: PlanSource | undefined): ClosedOutcome;
/** Agent time, cost, and findings ("9 findings" / "all decided") when there are some. */
export function closedFigures(detail: TaskDetail): readonly ClosedFigure[];
```

```ts
// apps/desktop/src/task/task-actions.ts
export type TaskAction = "open-in-vs-code" | "cancel" | "delete";
/** The Actions of a task, in order; none for a closed, cancelled, archived or unknown-phase task. */
export function taskActions(task: Task): readonly TaskAction[];
```

```tsx
// apps/desktop/src/task/TaskActions.tsx
/** The Actions block at the bottom of the side; nothing when `taskActions` is empty. */
export function TaskActions({ task }: { task: Task }): JSX.Element | null;
```

```tsx
// apps/desktop/src/task/RouteDocument.tsx
/** The Route document: the route section and its switch (moved from the side's Actions). */
export function RouteDocument({ task }: { task: Task }): JSX.Element | null;
```

```ts
// apps/desktop/src/task/plan-source.ts
/** "Read from <folder>/ on <branch>." or "Read from <folder>/ in the worktree." */
export function planSourceLine(source: PlanSource): string;
/** `<repo>/blob/<branch>/<folder>/<path>` from the task's pull request URL; undefined without a PR or a branch. */
export function planFileUrl(task: Task, source: PlanSource | undefined, path: string): string | undefined;
```

```ts
// apps/desktop/src/task/task-documents.ts
export type TaskDocument = /* … existing */ | "route";
export interface DocumentRow {
  readonly id: TaskDocument;
  readonly group: DocumentGroup;
  readonly label: string;
  readonly count: string | undefined;
  readonly tone: "human" | "done" | "failure" | "muted" | undefined;
  /** False for a placeholder ("after planning", "not found"): greyed, not clickable. */
  readonly selectable: boolean;
}
export function documentsOf(detail: TaskDetail, activity: readonly ActivityItem[], gates: readonly GateRound[] | undefined): DocumentRow[];
```

```ts
// apps/desktop/src/task/phase-times.ts
export interface PhaseTime {
  readonly phase: Phase;
  readonly seconds: number | undefined;
  readonly state: "done" | "current" | "upcoming";
  /** When a closed or cancelled task reached its end phase; shown in place of a duration. */
  readonly reachedAt?: string;
}
```

```ts
// apps/desktop/src/task/state-card-text.ts (gains `merged`; tone gains "done", closed/cancelled get "✓ merged 7 Dec" / "closed 7 Dec" / "✕ cancelled 6 Dec")
export function asideStatus(task: Task, need: Need, created: string | undefined, now: Date, readiness?: Readiness, queued?: QueueEntry, merged?: boolean): { text: string; tone: "human" | "running" | "done" | "muted" };
```

```css
/* apps/desktop/src/App.css, :root */
--space-head: 14px;
--space-card-y: 18px;
--space-doc-x: 28px;
--space-page-x: 32px;
--space-page-bottom: 48px;
--text-faint: #8a8a92;
--font-size-title: 18px;
```

Removed: `apps/desktop/src/app/moves.ts` `copyOfTask` (and its tests), `TaskAside`'s `Actions`/`Routing`, `TextLink`-styled Cancel/Delete/Remove, the task screen's own `<header className="topbar">`.

## Call Stack

Plan read (`GET …/plan`):
- `http::tasks::plan` → `Query::Plan { task }` → `api::queries::plan(services, task)`
  - `TaskSlug::new(task)?` → `services.plan_finder.find(&slug)?` → `PlanView::new(&slug, plan)`
- `PlanFinder::find(slug)`
  - `finder.find(slug)?` → `task`
  - `plans.list(&task)?` non-empty → `Plan { source: Worktree, files }`
  - else `plans.find_archived(&task)?` → `Some(plan)` → plan
  - else if `task.worktree_path.is_none()` and `task.phase` is `Closed` or `Cancelled` → `committed.find(&task)` → `Ok(Some(plan))` → plan; `Ok(None)` or `Err(_)` → `Plan::none()`
  - else `Plan::none()`
- `GitCommittedPlanRepository::find(task)`
  - `configs.find()` → `plan_path(&task.slug)` (e.g. `openspec/changes/<slug>`), `base_branch`; parent `openspec/changes`
  - for `reference` in [`origin/<base>`, `<base>`]: `git ls-tree --name-only <reference> <parent>/archive/` in `paths.root()` → newest name ending `-<slug>` → `read_folder(reference, folder)` → `Plan { source: Folder { folder, branch: Some(<base>) }, files }`
  - else `read_folder(refs/heads/<slug>, plan_path)` (a missing branch lists nothing) → `Folder { folder: plan_path, branch: Some(<slug>) }`
  - else `git fetch --quiet origin <base>` in `paths.root()` (not successful → `Ok(None)`) → the archive on `refs/remotes/origin/<base>` again, as above → plan or `Ok(None)`
  - `read_folder`: `git ls-tree -r --name-only <ref> -- <folder>/` → per file `git show <ref>:<folder>/<file>` → `PlanFile { path: <file>, content }`
- Wiring: `MachineWiring::ports` → `committed_plans: Arc::new(GitCommittedPlanRepository::new(configs, paths))`; `Ports::fake` → `InMemoryCommittedPlanRepository::empty()`; `Services` → `PlanFinder::new(TaskFinder::new(tasks), plans, ports.committed_plans)`

Kept branch (every task answer):
- `TaskView::from(task)` → `kept_branch: task.kept_branch()` → `closing_entry()` with `to == Cancelled` and `from.has_worktree()` → `Some(slug)`

Task detail on the desktop:
- `httpFactory.detail(project, slug)` → `get(ofTask(…, "/plan"), WirePlan)` → `plan_files`, `plan_source: plan.source`
- `App` → `TaskScreen({ slug, projects, project, from, onProject: setProjectName })`
  - `TopBar({ projects, project, needYou: boardSections(project.tasks, project.name, status, now).needsYou.length, scheduler: status, screen: "board", onProject })`
  - `main.task-main` → `TaskBreadcrumb({ task, from })` → `StateCard(...)` → `div.task-documents` → `DocumentList({ rows, selected, onSelect })` + `TaskDocumentView(...)`
  - `TaskAside({ detail, readiness, queued, activity, onShowDocument })` → header (`#n`, `h1`, `PhaseBadge` + `asideStatus`) → `PullRequestCard` (live tasks only) → `PhasesSection` → Cost ("so far" | "total") → Activity (`PhaseMove` for a phase move) → `TaskActions({ task })`
- `StateCard` → `task.phase` is `closed` | `cancelled` → `ClosedCard({ detail, source: detail.plan_source })` → `closedOutcome` (cancelled: " · branch kept" when `task.kept_branch`), `closedFigures`, `PullRequestButton`/`OpenPullRequest` "Open PR"
- `documentsOf(detail, activity, gates)` → placeholder rows (`selectable: false`): Proposal "after planning" (backlog, planning, no plan file); Proposal/Design/Specs/Tasks "not found" (closed/cancelled, history left planning, no plan file); `route` row when `task.route`
- `TaskDocumentView` → `"route"` → `RouteDocument({ task })` → `RouteSection` + `factory.setRoute(...)` (moved from `TaskAside`)
- `PlanDocument`/`TasksDocument({ task, files, source })` → `planSourceLine(source)` when `source`; `task.worktree` ? "Open in VS Code" : `planFileUrl(task, source, path)` ? "Open on GitHub", a link → `openingOutside(app, url)`
- `TaskActions({ task })` → `taskActions(task)` → "Open in VS Code" → `openInEditor(task.worktree)`; "Cancel task" → `app.show({ name: "cancel", slug })`; "Delete task" → `factory.remove` → `app.go({ name: "board" })`

## Test Plan

1. Through the entry point (Rust acceptance tests in `crates/factory-core/src/api/tests/plan.rs` through `api.query(Query::Plan)`; desktop component tests through `renderApp` in `apps/desktop/src/task/TaskScreen.test.tsx` and `TaskAside.test.tsx`)
   - Plan of a task after its change moved
     - `it_should_show_the_files_of_a_plan` (updated): unchanged files, `source: None`.
     - `it_should_show_the_archived_plan_in_the_worktree`: worktree with only `openspec/changes/archive/2026-12-07-add-due-dates/proposal.md` (and an older `2026-11-01-add-due-dates/`) → that file, source folder of the newest, no branch.
     - `it_should_show_the_committed_plan_of_a_closed_task`: closed task, no worktree, `InMemoryCommittedPlanRepository::with(slug, plan on main)` → files and `source {folder, branch: "main"}`.
     - `it_should_show_no_plan_if_the_committed_read_fails`: closed task, `failing()` → `files: []`, `source: None`.
     - `it_should_skip_the_committed_read_for_a_task_not_ended`: backlog task without worktree → `files: []` and `asked()` empty.
     - `it_should_show_no_plan_files_if_the_task_has_no_worktree`, `it_should_show_no_plan_files_if_the_plan_path_leaves_the_worktree` (updated with `source: None`).
     - `it("should read where the plan was read from")` (`apps/desktop/src/api/http-factory.test.ts`): `GET …/plan` with `source` → `plan_source` on the detail; without it, absent.
   - Frame (TaskScreen.test.tsx)
     - `it("should show the board's top bar with the board current")`: Screens "Board" `aria-current="page"`, badge = the board's Needs you count; no "Next ›" nor "waiting on you" (replaces the three "walk through what waits" tests).
     - `it("should go back to the board from the breadcrumb")`: "‹ Board / #n"; clicking "‹ Board" shows the board.
     - `it("should go back to the archive from an archived task")` (updated): "‹ Archive / #n" goes to the Archive.
     - `it("should show the document list on a backlog task")`: Your request (current), Proposal "after planning" (disabled), Activity.
   - Documents (TaskScreen.test.tsx)
     - `it("should mark the selected document and grey placeholders")`: on a building task Questions "none" and Findings "none yet" muted, clicking Tasks makes it `aria-current`, the Questions row of a task with an open question reads "1 open · 10" with the human tone.
   - Header (TaskAside.test.tsx)
     - `it("should head the side with the number and title")` (updated): "#32" line, then the h1 title.
     - `it("should not show the slug or the branch")` (replaces the slug and branch tests).
     - `it("should say a merged task merged and when")`: "✓ merged 7 Dec"; `it("should say a cancelled task was cancelled and when")`: "✕ cancelled 6 Dec".
     - `it("should not show the pull request card on a closed task")`.
   - Phases, cost, activity (TaskAside.test.tsx)
     - `it("should list an ended task's phases as done with the date it closed")`: no `aria-current`, Closed "7 Dec 16:30".
     - `it("should say an ended task's cost in total")`: "$11.45 total".
     - `it("should show a phase move with both phase labels")`: latest row shows "Planning" and "Ready to build".
   - Actions (TaskAside.test.tsx)
     - `it("should offer open in vs code and cancel on a task at work")` (replaces "should offer cancel and the worktree on a task at work"): two buttons in Actions; Cancel opens the cancel dialog.
     - `it("should offer cancel alone on a task without a worktree")`.
     - `it("should offer only delete on a backlog task")` (updated: a button).
     - `it("should offer no actions on a closed or cancelled task")` (replaces "should still offer remove record on a task closed today"; the copy tests are deleted).
     - `it("should open the worktree in VS Code")`, `it("should open the worktree over SSH if the server's host is set")`, `it("should say if the system fails to open the worktree")` (updated: "Open in VS Code").
   - Route document (TaskAside.test.tsx)
     - `it("should show the route with its reasons and complexity")`, `it("should force a person on an auto route")`, `it("should show a refused auto route as a notice")` (updated: through Decisions › Route; nothing under Actions).
   - Closed state (TaskScreen.test.tsx)
     - `it("should show a merged task's outcome and figures")`: "✓ Merged", "7 Dec 16:30 · squashed into main · worktree and branch removed", "Open PR", "1 h 16 m", "$11.45", "9 findings", "all decided"; "Closed" at most once in the main column.
     - `it("should show a cancelled task's outcome")`: "✕ Cancelled", "by you · 6 Dec · branch kept", no "Open PR".
     - `it("should open the pull request from the closed card")`: "Open PR" opens the PR URL through the fake shell.
   - Plan of an ended task (TaskScreen.test.tsx)
     - `it("should read a merged task's tasks from the archive")`: detail with `plan_source` → Tasks "12 of 12", "Read from openspec/changes/archive/2026-12-07-board-polish/ on main.", "Open on GitHub" opens the blob URL.
     - `it("should list the plan as not found if a merged task has none")`: Proposal, Design, Specs, Tasks greyed "not found", disabled.
   - Branch a cancel kept (Rust: `api/tests/cancel.rs`, `api/tests/status.rs`; desktop: `http-factory.test.ts`, `TaskScreen.test.tsx`)
     - `it_should_say_the_branch_a_cancel_kept` (cancel.rs): a building task with a worktree cancelled → reply `TaskView { kept_branch: Some("add-due-dates"), ..TaskView::from(expected) }`, `worktree` and `branch` None.
     - `it_should_keep_no_branch_if_cancelled_in_the_backlog` (cancel.rs): backlog task cancelled → `kept_branch: None`.
     - `it_should_show_the_branch_a_cancelled_task_kept` (status.rs): seeded task cancelled from building (history) → status `kept_branch: Some(..)`.
     - `it_should_show_no_kept_branch_for_a_closed_task` (status.rs): seeded closed task → `kept_branch: None`.
     - `it("should read the branch a cancel kept")` (http-factory.test.ts): task JSON with `kept_branch` → on the task; `null` or absent → absent.
     - `it("should say branch kept for a task cancelled at work")` (TaskScreen.test.tsx): cancelled task with `kept_branch` and no `branch` → "by you · 6 Dec · branch kept".
     - `it("should not say branch kept for a task cancelled in the backlog")` (TaskScreen.test.tsx): no `kept_branch` → "by you · 6 Dec", no "branch kept".

2. Real adapters
   - `GitCommittedPlanRepository` (infrastructure tests in `git_committed_plan_repository.rs`, real `git` in a temp repo)
     - `it_should_find_the_archive_on_the_base_branch`: archive committed on `main` → files and `branch: Some("main")`.
     - `it_should_prefer_the_remote_base_branch`: `origin/main` (a second repo as remote, fetched) has the archive, local `main` not → found, branch "main".
     - `it_should_pick_the_newest_archive_of_the_task`: two dated folders → the newest.
     - `it_should_find_the_change_on_the_task_branch`: no archive, branch `add-due-dates` with the plan folder → `branch: Some("add-due-dates")`.
     - `it_should_find_nothing_if_no_branch_has_it`: → `None`.
     - `it_should_fetch_the_base_branch_if_no_reference_has_the_plan`: clone with `origin`; the archive is committed on the remote's `main` after the clone's last fetch, the task branch absent → found, `branch: Some("main")`.
     - `it_should_find_nothing_if_the_base_branch_cannot_be_fetched`: repository without `origin`, nothing local → `Ok(None)`.
   - `FilePlanRepository` (infrastructure tests in `file_plan_repository.rs`)
     - `it_should_find_the_archive_beside_the_plan_folder`.
     - `it_should_not_find_an_archive_outside_the_worktree`: archive folder a link outside → `None`.

3. Below the entry point
   - `apps/desktop/src/task/closed-card-text.test.ts` (supports Closed state)
     - `it("should say a squash merge into the source branch")`, `it("should leave out the branch if unknown")`, `it("should say rebased and merged by their method")`, `it("should say closed without a merged pull request")`, `it("should say a cancelled task kept its branch")`, `it("should leave out the branch kept without a branch")`, `it("should sum agent time and cost")`, `it("should leave out findings if none")`. The two "branch kept" tests take `kept_branch` as their input, not `branch`.
   - `apps/desktop/src/task/task-actions.test.ts` (supports Actions)
     - `it("should offer vs code and cancel on a live task with a worktree")`, `it("should offer cancel alone without a worktree")`, `it("should offer delete alone in the backlog")`, `it("should offer nothing on an ended, archived or unknown task")`.
   - `apps/desktop/src/task/plan-source.test.ts` (supports Plan of an ended task)
     - `it("should say the folder and the branch")`, `it("should say the folder in the worktree")`, `it("should build the github file url from the pull request")`, `it("should give no url without a pull request")`.
   - `apps/desktop/src/task/task-documents.test.ts` (supports Documents)
     - `it("should colour counts only when they matter")`: amber open question, red failing, green "12 of 12"/"passed"/"merged", muted otherwise.
     - `it("should say none and none yet for empty decisions")`, `it("should list proposal after planning in the backlog")`, `it("should list the plan as not found on an ended task")`, `it("should not list the plan of a task never planned")`, `it("should list the route under decisions")`.
   - `apps/desktop/src/task/phase-times.test.ts` (supports Phases)
     - `it("should list an ended task's phases as done with its end date")`, `it("should leave out phases a cancelled task never reached")`.
   - `apps/desktop/src/task/state-card-text.test.ts` (supports Header)
     - `it("should say merged, closed or cancelled with the day")`.

4. End to end
   - `e2e-tests/tests/happy-path.spec.js`, `a task goes from the board to a pull request the factory merges, and is closed` (updated): after the merge, commit `plan/archive/2026-12-08-add-due-dates-tasks/proposal.md` on `main` with a new `factory.commitOnMain(path, content)` helper, open the task: the Screens "Board" tab is current, the closed card reads "✓ Merged", Proposal shows "Read from plan/archive/2026-12-08-add-due-dates-tasks/ on main."; the pull request is opened from the closed card's "Open PR" (in place of the side's card); Phases has no `aria-current` and ends with "Closed".
   - `e2e-tests/tests/cancel.spec.js`, `a task whose agent is at work is cancelled from its screen and shows in Closed` (updated): after the cancel, the task's closed card reads "✕ Cancelled" and a line ending "branch kept".
   - `e2e-tests/tests/route.spec.js`, both tests (updated): the route is read and switched in the Route document (Decisions › Route), not the side.
   - `e2e-tests/tests/delete.spec.js`, `the record of a task cancelled today is removed from its screen`: deleted (feature dropped).
   - `e2e-tests/tests/cancel.spec.js` and any spec clicking "‹ Board" in the old bar or "Open worktree in VS Code" (updated to the breadcrumb / "Open in VS Code").
