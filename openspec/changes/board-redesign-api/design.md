## Review

- "Stop agent" (brief item 7) is split into its own task, as the brief allows for a big plan: this change has no stop command.
- Pull request status is stored on the task by each watch (`await_review`-style: no history, no `updated_at`), not a live `gh` call per status read nor in server memory only; a watch whose only change is the status publishes `changed`.
- Review state from each reviewer's latest GitHub decision, not `gh`'s `reviewDecision` (empty when the repository requires no review).
- Activity built from each task's timeline without session usage, not with it (reading every log's 256 KiB tail per page is too slow); questions asked or answered are the `needs-human` / `answered` history entries, no new kind.
- Activity paging: `before` (exclusive) + `limit` (1–200, default 50), not offsets; route is per project (`/projects/{p}/activity`).
- `changes` from `git diff --numstat <base>...HEAD` in the worktree, status only (null in lists); `current_log` filled by the server next to `problem`.
- Queue wait and agent slots need no server change: `waiting_since` and `max_agents` already exist; only the desktop types gain them.
- New/changed types: `PullRequestStatus`, `ReviewState`, `CiCheck`, `CheckResult`, `PullRequestReview.check_runs`, `Task.pull_request_status`, `BranchChanges`, `WorktreeRepository::find_changes`, `BranchChangesFinder`, `ActivityPage`, `Activity`, `ActivityEntry`, `ActivityFinder`, `TimelineFinderApi::find_without_usage`, `ActivityView`, `PullRequestStatusView`, `BranchChangesView`, `TaskView.{pull_request_status, changes, current_log}`, `Query::Activity`, `Reply::Activity`; TS `ActivityEntry`, `PullRequestStatus`, `BranchChanges`, `Factory.activity`, `followLog(…, tail?)`, `LiveTail`, `useLiveTail`, `liveTailLines`.
- API: new `GET /projects/{p}/activity`; `logs?follow=true&tail=N`; task views gain three fields. Stored: task record gains optional `pull_request_status` (absent = never watched). CLI text output unchanged.
- Assumed: desktop API methods for every new field are part of this change (the redesign UI is not, beyond LiveTail); the live tail shows "<Tool> <summary>" for a tool call and a message's first line; tail lines ≤ 50 always.
- Risks: every watcher test's expected task gains `pull_request_status`; entries with the same `at` across a page boundary can be skipped by an exclusive `before`.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Pull request status and branch changes on the task view
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Task {
    +pull_request_status: Option~PullRequestStatus~
    +with_pull_request_status(status) Task
  }
  class PullRequestStatus {
    +state: PullRequestState
    +review: ReviewState
    +up_to_date: bool
    +checks: Vec~CiCheck~
    +of(review) PullRequestStatus
  }
  class ReviewState
  class CiCheck {
    +name: String
    +result: CheckResult
  }
  class CheckResult
  class PullRequestReview {
    +check_runs: Vec~CiCheck~
  }
  class BranchChanges {
    +files: u32
    +insertions: u32
    +deletions: u32
  }
  class TaskView {
    +pull_request_status
    +changes
    +current_log
  }
  Task --> PullRequestStatus
  PullRequestStatus --> ReviewState
  PullRequestStatus --> CiCheck
  CiCheck --> CheckResult
  PullRequestStatus ..> PullRequestReview : of
  TaskView ..> Task
  TaskView ..> BranchChanges
  class Task:::changed
  class PullRequestStatus:::new
  class ReviewState:::new
  class CiCheck:::new
  class CheckResult:::new
  class PullRequestReview:::changed
  class BranchChanges:::new
  class TaskView:::changed
```

```mermaid
---
title: Project activity
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class ActivityFinder {
    +find(page) Activity
  }
  class TimelineFinder {
    +find_without_usage(task) Timeline
  }
  class ActivityPage {
    +before: Option~DateTime~
    +limit: usize
  }
  class Activity {
    +of(timelines, page) Activity
  }
  class ActivityEntry {
    +task: TaskSlug
    +title: Option~TaskTitle~
    +entry: TimelineEntry
  }
  class ActivityView
  class TimelineEntry
  ActivityFinder --> TimelineFinder
  ActivityFinder ..> ActivityPage
  ActivityFinder --> Activity
  Activity --> ActivityEntry
  ActivityEntry --> TimelineEntry
  ActivityView ..> Activity
  class ActivityFinder:::new
  class TimelineFinder:::changed
  class ActivityPage:::new
  class Activity:::new
  class ActivityEntry:::new
  class ActivityView:::new
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/pull_request/pull_request_state.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PullRequestState {
    Open,
    Merged,
    Closed,
}
```

```rust
// crates/factory-core/src/domain/pull_request/review_state.rs
/// What the reviewers decided, from each one's latest decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewState {
    None,
    Approved,
    ChangesRequested,
}

impl ReviewState {
    /// `ChangesRequested` if any reviewer's latest decision requests changes,
    /// else `Approved` if any approved, else `None`.
    pub fn of(decisions: &[ReviewDecision]) -> Self;
}
```

```rust
// crates/factory-core/src/domain/pull_request/check_result.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckResult {
    Passed,
    Failed,
    Pending,
    Skipped,
}
```

```rust
// crates/factory-core/src/domain/pull_request/ci_check.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiCheck {
    pub name: String,
    pub result: CheckResult,
}
```

```rust
// crates/factory-core/src/domain/pull_request/pull_request_status.rs
/// A pull request as the last watch read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestStatus {
    pub state: PullRequestState,
    pub review: ReviewState,
    /// The branch has every commit of its base.
    pub up_to_date: bool,
    pub checks: Vec<CiCheck>,
}

impl PullRequestStatus {
    pub fn of(review: &PullRequestReview) -> Self;
}
```

```rust
// crates/factory-core/src/domain/pull_request/mod.rs
pub mod check_result;
pub mod ci_check;
pub mod pull_request_status;
pub mod review_state;
```

```rust
// crates/factory-core/src/domain/pull_request/pull_request_review.rs
pub struct PullRequestReview {
    // … existing fields …
    /// Each check of the head, in GitHub's order.
    pub check_runs: Vec<CiCheck>,
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
pub struct Task {
    // … existing fields …
    /// The pull request as the last watch read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_request_status: Option<PullRequestStatus>,
}

impl Task {
    /// Not a move: no history, no `updated_at`.
    pub fn with_pull_request_status(self, status: PullRequestStatus) -> Self;
}
```

```rust
// crates/factory-core/src/domain/worktree/branch_changes.rs
/// What the commits of a branch change against its base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchChanges {
    pub files: u32,
    pub insertions: u32,
    pub deletions: u32,
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/git_worktree_repository.rs
pub trait WorktreeRepository: Send + Sync {
    // … existing methods …
    /// `git diff --numstat <base>...HEAD` in the worktree; None if it is missing.
    fn find_changes(&self, worktree: &Worktree) -> anyhow::Result<Option<BranchChanges>>;
}

#[cfg(test)]
impl InMemoryWorktreeRepository {
    pub fn with_changes(self, slug: &TaskSlug, changes: BranchChanges) -> Self;
}
```

```rust
// crates/factory-core/src/domain/services/branch_changes_finder.rs
pub struct BranchChangesFinder {
    configs: Arc<dyn ConfigRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
}

impl BranchChangesFinder {
    pub fn new(configs: Arc<dyn ConfigRepository>, worktrees: Arc<dyn WorktreeRepository>) -> Self;
}

pub trait BranchChangesFinderApi: Send + Sync {
    /// What the task's branch changes against the base; None without a worktree.
    fn find(&self, task: &Task) -> Result<Option<BranchChanges>, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/task_log/activity_page.rs
pub const DEFAULT_ACTIVITY_LIMIT: usize = 50;
pub const MAX_ACTIVITY_LIMIT: usize = 200;

/// Which entries of the activity to answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityPage {
    before: Option<DateTime<Utc>>,
    limit: usize,
}

impl ActivityPage {
    /// "limit must be between 1 and 200, not <n>";
    /// "before must be an RFC 3339 time, not '<value>'".
    pub fn new(before: Option<&str>, limit: Option<u32>) -> Result<Self, ValidationError>;
    pub fn before(&self) -> Option<DateTime<Utc>>;
    pub fn limit(&self) -> usize;
}
```

```rust
// crates/factory-core/src/domain/task_log/activity.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEntry {
    pub task: TaskSlug,
    pub title: Option<TaskTitle>,
    pub entry: TimelineEntry,
}

/// Every task's timeline entries, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity(pub Vec<ActivityEntry>);

impl Activity {
    /// Newest first (ties by slug), only older than `page.before()`, at most `page.limit()`.
    pub fn of(timelines: Vec<(Task, Timeline)>, page: &ActivityPage) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task_log/mod.rs
pub mod activity;
pub mod activity_page;
```

```rust
// crates/factory-core/src/domain/services/timeline_finder.rs
pub trait TimelineFinderApi: Send + Sync {
    fn find(&self, slug: &TaskSlug) -> Result<Timeline, TaskError>;
    /// The task's timeline with no session usage: no log is read.
    fn find_without_usage(&self, task: &Task) -> Result<Timeline, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/activity_finder.rs
pub struct ActivityFinder {
    tasks: Arc<dyn TaskRepository>,
    timeline: TimelineFinder,
}

impl ActivityFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, timeline: TimelineFinder) -> Self;
}

pub trait ActivityFinderApi: Send + Sync {
    /// Every task's timeline without usage, merged into the page asked for.
    fn find(&self, page: &ActivityPage) -> Result<Activity, TaskError>;
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields …
    pub activity: ActivityFinder,
    pub changes_finder: BranchChangesFinder,
}
```

```rust
// crates/factory-core/src/api/query.rs
pub enum Query {
    // … existing variants …
    /// Every task's timeline entries, newest first, a page at a time.
    Activity { before: Option<String>, limit: Option<u32> },
}
```

```rust
// crates/factory-core/src/api/queries.rs
fn activity(services: &Services, before: Option<String>, limit: Option<u32>) -> Result<ActivityView, ApiError>;
// status(): changes: services.changes_finder.find(&summary.task)?.map(BranchChangesView::from)
```

```rust
// crates/factory-core/src/api/reply.rs
pub enum Reply {
    // … existing variants …
    Activity(ActivityView),
}
// views! { …, Activity(ActivityView) }
```

```rust
// crates/factory-core/src/views/activity_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityView {
    pub entries: Vec<ActivityEntryView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEntryView {
    pub task: String,
    pub title: Option<String>,
    pub entry: TimelineEntryView,
}

impl From<Activity> for ActivityView {
    fn from(activity: Activity) -> Self;
}

/// One line per entry: `<task>  <the entry as the timeline prints it>`.
impl fmt::Display for ActivityView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}
```

```rust
// crates/factory-core/src/views/pull_request_status_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestStatusView {
    pub state: String,
    pub review: String,
    pub up_to_date: bool,
    pub checks: Vec<CiCheckView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiCheckView {
    pub name: String,
    pub result: String,
}

impl From<PullRequestStatus> for PullRequestStatusView {
    fn from(status: PullRequestStatus) -> Self;
}
```

```rust
// crates/factory-core/src/views/branch_changes_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchChangesView {
    pub files: u32,
    pub insertions: u32,
    pub deletions: u32,
}

impl From<BranchChanges> for BranchChangesView {
    fn from(changes: BranchChanges) -> Self;
}
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields …
    /// The pull request as the last watch read it; null until watched.
    #[serde(default)]
    pub pull_request_status: Option<PullRequestStatusView>,
    /// What the branch changes against its base; only the status reads it.
    #[serde(default)]
    pub changes: Option<BranchChangesView>,
    /// The log of the session the server's scheduler has at work; null otherwise.
    #[serde(default)]
    pub current_log: Option<String>,
}
// From<TaskSummary>: pull_request_status from the task, changes: None, current_log: None
```

```rust
// crates/factory-server/src/http/dto.rs
pub struct RequestQuery {
    // … existing fields …
    /// `GET …/activity`: only entries strictly older than this RFC 3339 time.
    #[serde(default)]
    pub before: Option<String>,
    /// `GET …/activity`: at most this many entries.
    #[serde(default)]
    pub limit: Option<u32>,
    /// `GET …/logs?follow=true`: start with only the last N lines.
    #[serde(default)]
    pub tail: Option<usize>,
}
```

```rust
// crates/factory-server/src/http/projects.rs
/// `GET /projects/{p}/activity`.
pub async fn activity(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError>;
```

```rust
// crates/factory-server/src/http/mod.rs
// .route("/projects/{project}/activity", get(projects::activity))
```

```rust
// crates/factory-server/src/http/log_stream.rs
/// The lines of the log, from its first one, or only its last `tail` lines first.
pub fn lines(scheduler: Scheduler, source: LogSource, tail: Option<usize>) -> LogLines;

async fn follow(
    writing: impl Fn() -> bool,
    log: PathBuf,
    tail: Option<usize>,
    lines: &Sender<Result<SseEvent, Infallible>>,
);

/// The last `tail` of `lines`, or all of them without a tail.
fn last(lines: Vec<String>, tail: Option<usize>) -> Vec<String>;
```

```rust
// crates/factory-server/src/scheduler/mod.rs
impl Scheduler {
    /// The task views of a reply, each with the problem the scheduler
    /// recorded for it and the name of the log of its session at work.
    pub fn with_problems(&self, project: &str, reply: Reply) -> Reply;
}
// watch(): unchanged also requires task.pull_request_status == before.pull_request_status
```

```ts
// apps/desktop/src/api/factory.ts
export type CheckResult = "passed" | "failed" | "pending" | "skipped";

/** A task's pull request as the factory last read it. */
export interface PullRequestStatus {
  state: "open" | "merged" | "closed";
  review: "none" | "approved" | "changes-requested";
  up_to_date: boolean;
  checks: { name: string; result: CheckResult }[];
}

/** What a task's branch changes against its base. */
export interface BranchChanges {
  files: number;
  insertions: number;
  deletions: number;
}

export interface Task {
  // … existing fields …
  /** Null until the factory watched the pull request; absent from older servers. */
  pull_request_status?: PullRequestStatus | null;
  /** Only in a task's detail; null without a worktree. */
  changes?: BranchChanges | null;
  /** The log of the session at work on the task; null when none. */
  current_log?: string | null;
}

/** One entry of a project's activity: a timeline entry and its task. */
export interface ActivityEntry {
  task: string;
  title: string | null;
  entry: TimelineEntry;
}

export interface SchedulerStatus {
  max_agents: number;
  running: { project: string; task: string; log: string | null }[];
  queue: { project: string; task: string; waiting_since: string; paused: boolean; problem: string | null }[];
  // … existing fields …
}

export interface Factory {
  // … existing methods …
  /** The project's activity, newest first: before a time, at most `limit` entries. */
  activity(project: string, page?: { before?: string; limit?: number }): Promise<ActivityEntry[]>;
  /** … With `tail`, only the last `tail` lines written so far, then each new one. */
  followLog(project: string, slug: string, name: string, listener: LogListener, tail?: number): () => void;
}
```

```ts
// apps/desktop/src/board/live-tail.ts
/** How many lines a card follows its log from. */
export const LIVE_TAIL_FROM = 50;
/** How many entries a card shows. */
export const LIVE_TAIL_SHOWN = 5;

/** The last `LIVE_TAIL_SHOWN` entries, one line each: "<Tool> <summary>", a message's first line, a raw line as it is. */
export function liveTailLines(transcript: Transcript): string[];
```

```ts
// apps/desktop/src/app/useLiveTail.ts
/** Follows `log` with tail LIVE_TAIL_FROM while mounted and `log` stays the same; the lines to show. Empty on failure. */
export function useLiveTail(project: string, slug: string, log: string): string[];
```

```tsx
// apps/desktop/src/board/LiveTail.tsx
/** The last tool calls and messages of a running agent, with a cursor; nothing until there is a line. */
export function LiveTail({ project, slug, log }: { project: string; slug: string; log: string }): JSX.Element | null;
```

```tsx
// apps/desktop/src/board/TaskCard.tsx
// under the status line:
// {task.agent_running && task.current_log && <LiveTail key={task.current_log} project={app.project} slug={task.slug} log={task.current_log} />}
```

```ts
// apps/desktop/src/api/fake-task.ts
/** The task's activity entries, newest first. */
export function activityOf(fake: FakeTask): ActivityEntry[];
// the fake's task view: current_log = the open session's log while agent_running
```

```js
// e2e-tests/fakes/agent.mjs
// behaviour 'tools-and-hold' (any phase): prints a stream-json Read and Bash tool call, then holds
```

## Call Stack

Activity:
- `GET /api/v1/projects/{p}/activity?before&limit` → `projects::activity(factory, project, query)` → `run_blocking` → `Factory::query(&selector, Query::Activity { before, limit })` → `queries::activity(services, before, limit)`
  - `ActivityPage::new(before.as_deref(), limit)?` (→ 400 `invalid-input`)
  - `services.activity.find(&page)` → `tasks.list()` → for each task `timeline.find_without_usage(&task)` (`log.list(slug)`, session starts from the log names, `Timeline::merge`) → `Activity::of(timelines, &page)`
  - `ActivityView::from(activity)`

Pull request status:
- `Scheduler::watch_pull_requests` → `watch(selector, key, before)` → `Api::execute(Command::Watch)` → `PullRequestWatcher::watch(slug)`
  - `pull_requests.find_review(slug, bots)` (reads `check_runs` from `statusCheckRollup`) → `store_unseen`
  - `let stamped = task.clone().with_pull_request_status(PullRequestStatus::of(&review))` → `act(stamped, &review, &config)` → save when `watched != task`
  - back in `Scheduler::watch`: publish `changed` unless `updated_at`, `phase`, `waits_on` and `pull_request_status` are all unchanged
- `GET …/tasks/{t}` → `TaskView::from(summary)` maps `task.pull_request_status`

Changes:
- `queries::status(services, task)` → `services.changes_finder.find(&summary.task)` → None if `task.worktree_path` is None, else `configs.find()` → `worktrees.find_changes(&Worktree::for_task(&slug, &base_branch))` → `git diff --numstat <base>...HEAD`

Current log:
- `tasks::status` / `tasks::list` / `projects::board` → `Scheduler::with_problems(project, reply)` → `with_problem(project, task)`: under the state's lock, `current_log` = file name of `state.run(key).log`

Tail:
- `GET …/logs?follow=true&name&tail` → `tasks::logs` → `followed(…)` → `log_stream::lines(scheduler, source, query.tail)`
  - `Live` → `follow(writing, log, tail, &lines)`: first `Tail::read()` passed through `last(lines, tail)`, later reads whole
  - `Ended(content)` → `send_all(last(content.lines(), tail))`

LiveTail:
- `TaskCard` (agent_running, current_log) → `<LiveTail key=current_log>` → `useLiveTail(project, slug, log)` → `factory.followLog(project, slug, log, listener, LIVE_TAIL_FROM)`; `listener.line` batches into `readMore(transcript, [line])`; cleanup on unmount stops the stream → `liveTailLines(transcript)`

## Test Plan

### 1. Through the entry point

Core API (`crates/factory-core/src/api/tests.rs`):
- `it_should_list_the_activity_of_every_task_newest_first`: two tasks' history, gate and run-failed entries merged newest first, each with slug and title.
- `it_should_list_the_activity_older_than_before`: `before` drops that entry and newer ones.
- `it_should_list_at_most_limit_activity_entries`: `limit: Some(2)` keeps the two newest.
- `it_should_list_sessions_in_the_activity_without_usage`: a session whose log has a result line has `usage: None`.
- `it_should_fail_activity_if_limit_is_out_of_range`: `limit: Some(0)` → `invalid-input` "limit must be between 1 and 200, not 0".
- `it_should_fail_activity_if_before_is_not_a_time`: `before: Some("yesterday")` → `invalid-input` "before must be an RFC 3339 time, not 'yesterday'".
- `it_should_show_what_a_task_s_branch_changes`: status of a task with a worktree and fake changes `{2, 4, 1}` has `changes`.
- `it_should_show_no_changes_for_a_task_without_a_worktree`: backlog task → `changes: None`.
- `it_should_show_the_pull_request_status_of_a_watched_task`: a stored task with a status → `pull_request_status` view with kebab-case strings.

Watcher (`crates/factory-core/src/domain/services/pull_request_watcher.rs`):
- `it_should_record_the_pull_request_status_a_watch_reads`: open, approved, behind 1, checks passed + pending → stored status; `updated_at` and history unchanged.
- `it_should_record_changes_requested_if_a_reviewer_s_latest_decision_requests_them`: alice approves, bob requests changes → `ChangesRequested`; bob later approves → `Approved`.
- `it_should_record_the_pull_request_status_of_a_watch_that_changes_nothing_else`: a task waiting for checks whose checks moved from pending to passed is saved with the new status.
- `it_should_record_the_merged_status_of_a_task_merged_outside`: the closed task carries `state: Merged`.

Server (`crates/factory-server/src/http/tests.rs`):
- `it_should_answer_the_activity_of_a_project`: `GET /projects/{p}/activity?limit=1` → 200 `ActivityView` with one entry.
- `it_should_fail_activity_if_limit_is_not_a_number`: `limit=many` → 400 `invalid-input` starting "invalid query: ".
- `it_should_follow_the_last_lines_of_a_session_at_work`: written `one\ntwo\nthree\n`, `tail=2`, then `four\n` → `two`, `three`, `four`, `end`.
- `it_should_follow_the_last_lines_of_a_log_that_is_over`: `one\ntwo\n`, `tail=1` → `two`, `end`.
- `it_should_follow_only_new_lines_with_a_tail_of_zero`: `tail=0` on a live log → only what is written after.
- `it_should_carry_the_log_of_the_session_at_work_in_task_views`: a held agent → status, list and `/tasks` carry `current_log`.
- `it_should_carry_no_current_log_if_no_session_is_at_work`: idle task → `current_log: null`.

Scheduler (`crates/factory-server/src/scheduler/tests.rs`):
- `it_should_say_a_watch_that_only_changes_the_pull_request_status`: a watch whose only change is a check passing publishes `changed`.

Desktop API (`apps/desktop/src/api/http-factory.test.ts`):
- `it("should read the activity of a project")`: `GET …/projects/todo-cli/activity` → entries.
- `it("should ask for the activity before a time and up to a limit")`: query carries `before` and `limit`.
- `it("should follow only the last lines of a log if told a tail")`: the stream URL carries `tail=50`.

Fake factory (`apps/desktop/src/api/fake-factory.test.ts`):
- `it("should follow only the last lines of a fake log if told a tail")`.
- `it("should give a running fake task its current log")`: after `run`, the board task has `current_log` = its open session's log; null once it ends.
- `it("should list the fake activity of a project newest first")`.

Board (`apps/desktop/src/board/TaskCard.test.tsx`):
- `it("should show the last tool calls and messages of a running agent")`: "Planning: reading the plan.", "Read openspec/changes/<slug>/tasks.md", "Bash cargo test", "The tests pass." and a cursor.
- `it("should show no live tail while no agent runs")`.
- `it("should stop following the log once the agent stops")`: rerender with `agent_running: false` → tail gone, the fake has no follower left.
- `it("should follow the new log when the current log changes")`: rerender with another `current_log` → the old follower stops, the new log's lines show.
- `it("should show no live tail if the log cannot be followed")`: fake refuses `followLog` → no tail, no notice.

### 2. Real adapters

GitHub (`crates/factory-core/src/infrastructure/repositories/github_pull_request_repository.rs`):
- `it_should_read_each_check_with_its_result`: `statusCheckRollup` rows → `check_runs` passed, failed, pending, skipped (SUCCESS, FAILURE, IN_PROGRESS, SKIPPED/NEUTRAL, StatusContext `SUCCESS`/`PENDING`), in order.
- `it_should_read_the_review_of_a_pull_request` (existing): expected review gains `check_runs`.

Git (`crates/factory-core/src/infrastructure/repositories/git_worktree_repository.rs`):
- `it_should_count_the_files_and_lines_a_branch_changes`: commit adding a 3-line file and changing one line → `{2, 4, 1}`; uncommitted edits not counted.
- `it_should_count_a_binary_file_without_lines`.
- `it_should_find_no_changes_if_the_worktree_is_missing`.

Task files (`crates/factory-core/src/infrastructure/repositories/file_task_repository.rs`):
- `it_should_read_a_task_stored_without_a_pull_request_status`: a stored JSON without the field → `pull_request_status: None`.

### 3. Below the entry point

- `it_should_take_a_page_with_a_limit_from_1_to_200` (`domain/task_log/activity_page.rs`): 1, 200, absent → 50.
- `it_should_reject_a_limit_outside_1_to_200` (same file): 0, 201.
- `it_should_reject_a_before_that_is_not_rfc_3339` (same file).
- `it("should give the last five entries one line each")` (`apps/desktop/src/board/live-tail.test.ts`).
- `it("should give a message's first line only")` (same file).
- `it("should give a tool call as its name and what it works on")` (same file).

### 4. End to end

- `a running agent's card shows its live tail` (`e2e-tests/tests/live-tail.spec.js`): script planning `tools-and-hold`, plan a task, assert the Planning card shows "Read …" and "Bash …" lines, release, assert the tail is gone.
