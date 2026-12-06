## Review

- Board feedback on #53: per-project task numbers, chip colours, compact Activity, one-line filters, PR links, lighter titles and a two-window Claude usage widget; e.g. the board now lists "#53 Board redesign", an Activity row "14:11 #53 Board redesign / [Ready to build] Moved here", and the sidebar shows "5-hour window 26% · resets 18:00 · in 4h 0m" and "Weekly 45% · resets Wed 22:00 · in 3d 8h".
- Task numbers are allocated under the existing task-creation lock (max + 1), not by an atomic repository write: every creation already holds that lock, so it is the same guarantee without a new port method.
- Existing tasks are numbered by a `NumberTasks` command run at server start and before every `add`, each task under its own lock; not derived on read, so the number is stored as asked and never shifts.
- Claude usage is kept past resets and the board marks a past window "—", not the server nulling it; it is saved to `FACTORY_HOME/claude-usage.json`, not only in memory, so a restart still shows it.
- A later reading replaces the windows it has and keeps the ones it lacks; unknown window statuses read as `allowed`.
- Activity rows drop history notes entirely (the task screen has them), with short wording only for "N question(s)" and "N finding(s) need a decision", not a truncated note.
- New/changed types: `TaskNumber`, `Task.number`, `TaskNumberer`, `ClaudeUsage`, `UsageWindow`, `WindowStatus`, `ClaudeUsageView`, `UsageWindowView`, port `ClaudeUsageRepository`; desktop `ClaudeUsageWidget`, `PullRequestLink`, `claudeUsageWidget`.
- Storage/API: `number` in `task.json` and task/activity views; new `claude-usage.json`; **breaking** `claude_usage` shape `{as_of, five_hour, seven_day}` (board and server ship together).
- Out of scope: an Archive list (not built yet: it gets `#n` through `TaskTitle` when it is), numbers in CLI text output, reusing no number ever (a removed highest task's number is given again).
- Assumptions: Done today drops "✕ cancelled" too and keeps "merged ·" before a merged PR; a null `claude_usage` shows "—" rows; Backlog = slate `#3d4f66`/`#e2e9f2`, Closed = olive `#4f5a1e`/`#eef0d8`, Cancelled stays gray.
- Risks: `NumberTasks` takes the creation lock then task locks (nothing takes them in the other order); old desktop builds read the new `claude_usage` wrongly until updated.
- Decided in verification: `PullRequestLink` takes `url: string | null` and renders nothing for null, not a `string` its callers guard, so both sections pass `pull_request_url` as is.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Task numbers and Claude usage types
---
classDiagram
    class Task { number: Option~TaskNumber~ }
    class TaskNumber { u32 }
    class TaskNumberer
    class TaskCreator
    class ClaudeUsage { as_of; five_hour; seven_day }
    class UsageWindow { percent; resets_at; status }
    class WindowStatus { Allowed; AllowedWarning; Rejected }
    class ClaudeUsageView
    class UsageWindowView
    class ClaudeUsageRepository
    class Scheduler
    Task --> TaskNumber
    TaskNumberer --> Task
    TaskCreator --> TaskNumber
    ClaudeUsage --> UsageWindow
    UsageWindow --> WindowStatus
    ClaudeUsageView --> UsageWindowView
    Scheduler --> ClaudeUsage
    Scheduler --> ClaudeUsageRepository
    class Task:::changed
    class TaskNumber:::new
    class TaskNumberer:::new
    class TaskCreator:::changed
    class ClaudeUsage:::changed
    class UsageWindow:::new
    class WindowStatus:::new
    class ClaudeUsageView:::changed
    class UsageWindowView:::new
    class ClaudeUsageRepository:::new
    class Scheduler:::changed
    classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
    classDef changed fill:#fff1c2,stroke:#b58900,color:#000
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task_number.rs
/// A task's short number in its project: 1, 2, 3…
pub struct TaskNumber(u32);

impl TaskNumber {
    /// Fails on 0.
    pub fn new(value: u32) -> Result<Self, ValidationError>;
    /// 1 when there is none, else one more than `last`.
    pub fn after(last: Option<TaskNumber>) -> Self;
    /// The numbers to give the tasks without one: oldest first (ties by slug),
    /// after the highest number among `tasks`.
    pub fn for_unnumbered(tasks: &[Task]) -> Vec<(TaskSlug, TaskNumber)>;
    pub fn value(&self) -> u32;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
pub struct Task {
    /// Absent in records stored before numbers (read as None), until they are numbered.
    pub number: Option<TaskNumber>,
    // … every existing field
}

impl Task {
    pub fn with_number(self, number: TaskNumber) -> Self;
}
```

```rust
// crates/factory-core/src/domain/services/task_numberer.rs
pub struct TaskNumberer {
    tasks: Arc<dyn TaskRepository>,
}

pub trait TaskNumbererApi: Send + Sync {
    /// The numbers the project's unnumbered tasks get, by creation date.
    fn unnumbered(&self) -> Result<Vec<(TaskSlug, TaskNumber)>, TaskError>;
    /// Gives the task `number` unless it has one already; the task as stored.
    fn number(&self, slug: &TaskSlug, number: TaskNumber) -> Result<Task, TaskError>;
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    /// Numbers the project's tasks stored without a number. Not a CLI verb.
    NumberTasks,
    // … every existing variant
}
```

```rust
// crates/factory-core/src/domain/task_log/activity.rs
pub struct ActivityEntry {
    pub task: TaskSlug,
    pub number: Option<TaskNumber>,
    pub title: Option<TaskTitle>,
    pub entry: TimelineEntry,
}
```

```rust
// crates/factory-core/src/domain/agent/claude_usage.rs
/// Claude's usage windows, as the last `rate_limit_event` read said them.
pub struct ClaudeUsage {
    pub as_of: Option<DateTime<Utc>>,
    pub five_hour: Option<UsageWindow>,
    pub seven_day: Option<UsageWindow>,
}

impl ClaudeUsage {
    pub fn from_log_tail(tail: &str) -> Option<Self>;
    /// `newer`'s `as_of` and each window it has; this one's where it has none.
    pub fn updated_by(self, newer: ClaudeUsage) -> Self;
}
// `holds_at` is removed.

// crates/factory-core/src/domain/agent/usage_window.rs
pub struct UsageWindow {
    /// `utilization` × 100, rounded.
    pub percent: u32,
    pub resets_at: DateTime<Utc>,
    pub status: WindowStatus,
}

// crates/factory-core/src/domain/agent/window_status.rs
/// Serialised as "allowed", "allowed_warning", "rejected".
pub enum WindowStatus {
    Allowed,
    AllowedWarning,
    Rejected,
}

impl WindowStatus {
    /// Anything else, or nothing, is `Allowed`.
    pub fn parse(value: Option<&str>) -> Self;
}
```

```rust
// crates/factory-core/src/views/claude_usage_view.rs
pub struct ClaudeUsageView {
    /// RFC 3339 UTC with `Z`, whole seconds.
    pub as_of: Option<String>,
    pub five_hour: Option<UsageWindowView>,
    pub seven_day: Option<UsageWindowView>,
}

pub struct UsageWindowView {
    pub percent: u32,
    pub resets_at: String,
    pub status: String,
}
```

```rust
// crates/factory-server/src/scheduler/file_claude_usage_repository.rs
/// `claude-usage.json` in the factory's home.
pub trait ClaudeUsageRepository: Send + Sync {
    fn find(&self) -> anyhow::Result<Option<ClaudeUsage>>;
    fn save(&self, usage: &ClaudeUsage) -> anyhow::Result<()>;
}

pub struct FileClaudeUsageRepository {
    home: PathBuf,
}
```

```rust
// crates/factory-server/src/scheduler/mod.rs
impl Scheduler {
    /// Starts with the usage `usages` saved; an unreadable file is said on stderr and read as none.
    pub fn new(
        api: Api,
        events: EventBus,
        pauses: Arc<dyn PauseRepository>,
        usages: Arc<dyn ClaudeUsageRepository>,
        agents: AgentHost,
        clock: Arc<dyn Clock>,
        max_agents: usize,
    ) -> anyhow::Result<Self>;
}

// crates/factory-server/src/factory.rs
impl Factory {
    /// Runs `NumberTasks` in every project; failures said on stderr. Blocks until done.
    pub fn number_tasks(&self);
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task { number: number | null; /* … */ }
export interface ActivityEntry { task: string; number: number | null; title: string | null; entry: TimelineEntry }
export type WindowStatus = "allowed" | "allowed_warning" | "rejected";
export interface UsageWindow { percent: number; resets_at: string; status: WindowStatus }
export interface ClaudeUsage { as_of: string | null; five_hour: UsageWindow | null; seven_day: UsageWindow | null }

// apps/desktop/src/board/claude-usage-widget.ts
export type UsageRowState = "normal" | "high" | "limited" | "reset" | "unknown";
export interface UsageRow { readonly label: "5-hour window" | "Weekly"; readonly percent: string; readonly fill: number; readonly state: UsageRowState; readonly line: string }
export interface UsageWidget { readonly asOf: string | undefined; readonly rows: readonly UsageRow[]; readonly paused: string | undefined }
export function claudeUsageWidget(usage: ClaudeUsage | null, queued: number, now: Date): UsageWidget;

// apps/desktop/src/app/time.ts
export function weekdayTime(iso: string): string;           // "Wed 22:00"
export function untilText(iso: string, now: Date): string;   // "42m", "4h 0m", "3d 8h"

// apps/desktop/src/board/ClaudeUsageWidget.tsx
export function ClaudeUsageWidget({ scheduler }: { scheduler: SchedulerStatus | null }): JSX.Element;

// apps/desktop/src/board/PullRequestLink.tsx
export function PullRequestLink({ url }: { url: string | null }): JSX.Element | null;

// apps/desktop/src/board/activity-rows.ts
export interface ActivityRow { readonly at: string; readonly number: number | undefined; readonly title: string; readonly text: string; readonly phase: Phase }
export function activityRow(activity: ActivityEntry): ActivityRow;

// apps/desktop/src/board/task-text.ts
export function numberedHeading(task: Task): string;         // "#53 Board redesign"
// claudeUsageText is removed.

// apps/desktop/src/board/ended-text.ts
export function endedText(task: Task): string | undefined;   // "merged" or nothing
```

## Call Stack

Adding a task:
```
commands::add(services, description, slug)
  services.lock_creation()
  number_unnumbered(services)                             // see below; creation lock already held
  services.creator.create(slug, description)
    tasks.list() -> max number
    Task::create(slug, description, now).with_number(TaskNumber::after(max))
    tasks.save(&task)
```

Numbering existing tasks (server start, and `add`):
```
server::launch -> Factory::number_tasks()                 // before serving
  for each project: Api::execute(project, Command::NumberTasks)
    commands::number_tasks(services)
      services.lock_creation()
      number_unnumbered(services)
        services.numberer.unnumbered()                      // tasks.list(), TaskNumber::for_unnumbered
        for (slug, number): services.lock(&slug); services.numberer.number(&slug, number)
          tasks.find(slug) -> if number is None: task.with_number(number); tasks.save
      -> Reply::Tasks(the project's tasks)
```

Claude usage:
```
Scheduler::new(.., usages, ..) -> state.claude_usage = usages.find() (Err -> eprintln, None)
Scheduler::status() / session_ended(key)
  note_claude_usage(logs)
    text_files::tail(log, 256 KiB) -> ClaudeUsage::from_log_tail
    kept = state.claude_usage.map(|old| old.updated_by(said)).or(said)
    if kept changed: state.claude_usage = kept; usages.save(&kept) (Err -> eprintln)
  claude_usage() -> state.claude_usage.map(ClaudeUsageView::from)   // no reset filter
GET /scheduler -> SchedulerView { claude_usage, .. }
```

Board:
```
Board -> aside.board-sidebar
  ClaudeUsageWidget({ scheduler: status })
    claudeUsageWidget(status.claude_usage, status.queue.length, useNow())
  ActivityColumn({ project })
    activityRow(entry) -> <button onClick=app.go({ name: "task", slug: entry.task })>
TaskTitle(task) -> numberedHeading(task)
DoneTodaySection -> endedText(task), PullRequestLink({ url }) -> openOutside(url)
PullRequestsSection -> PullRequestLink({ url })
```

## Test Plan

### 1. Through the entry point

Task numbers at creation (`crates/factory-core/src/api/tests.rs`):
- `it_should_number_the_first_task_of_a_project_one`: `add` replies a task view with `number: 1`.
- `it_should_number_a_new_task_after_the_highest`: tasks 1 and 3 stored; `add` gives 4.
- `it_should_number_unnumbered_tasks_before_adding_one`: two tasks stored without number; `add` leaves them 1 and 2 by creation date and the new one 3.

Numbering existing tasks (`crates/factory-core/src/api/tests.rs`):
- `it_should_number_unnumbered_tasks_by_creation_date`: `NumberTasks` on three unnumbered tasks; list has 1, 2, 3 oldest first.
- `it_should_number_unnumbered_tasks_after_the_highest_number`: one task numbered 5, two unnumbered; they get 6 and 7.
- `it_should_keep_the_number_of_a_numbered_task`: `NumberTasks` changes nothing stored when all are numbered.

Numbers in views (`crates/factory-server/src/http/tests.rs`):
- `it_should_answer_the_activity_with_task_numbers`: activity entries carry `number`.
- `it_should_answer_the_board_with_task_numbers`: `GET /tasks` tasks carry `number`.

Claude usage from logs (`crates/factory-server/src/scheduler/tests.rs`):
- `it_should_report_the_claude_usage_an_agent_at_work_printed` (updated): both windows and `as_of`.
- `it_should_report_the_latest_claude_usage_of_a_log` (updated shape).
- `it_should_report_a_window_at_its_limit`: `rejected` status, percent 100.
- `it_should_keep_a_window_a_later_reading_lacks`.
- `it_should_keep_the_claude_usage_past_its_reset` (replaces `it_should_report_no_claude_usage_once_it_resets`).
- `it_should_keep_the_claude_usage_after_the_session_ends`, `it_should_report_the_claude_usage_printed_well_before_the_end_of_a_log`, `it_should_keep_the_last_claude_usage_if_a_log_says_none` (updated shape).

Claude usage saved (`crates/factory-server/src/scheduler/tests.rs`):
- `it_should_save_the_claude_usage_it_reads`: the file repository finds the reading.
- `it_should_report_the_saved_claude_usage_after_a_restart`: a new scheduler over the same home reports it with no run.
- `it_should_report_no_claude_usage_if_the_saved_file_is_unreadable`.

Numbers on the board (`apps/desktop/src/board/Board.test.tsx`, `apps/desktop/src/task/TaskScreen.test.tsx`):
- `should show each task's number before its title in every section`
- `should show the title alone if the task has no number`
- `should show the task's number in the header` (TaskScreen)

Compact activity (`apps/desktop/src/board/ActivityColumn.test.tsx`):
- `should list the project's activity newest first` (updated): time, `#n`, title, badge, short text per row.
- `should open the task of an activity row`
- `should not show a long note in an activity row`

Done today and PR links (`apps/desktop/src/board/DoneTodaySection.test.tsx`, `PullRequestsSection.test.tsx`):
- `should link the pull request of a closed task`: link "PR #53 ↗", no "✓ closed".
- `should say merged beside the pull request of a merged task`
- `should say nothing beside a cancelled task`: no "✕ cancelled".
- `should open the pull request from its link` (PullRequestsSection): the fake shell got the URL.

Claude usage widget (`apps/desktop/src/board/Board.test.tsx`):
- `should show both claude usage windows above the activity`: header, as of, rows in order, before the Activity region.
- `should not show the claude usage in the top bar` (replaces the top bar usage test).
- `should say agents are paused when a window is at its limit`: red row and the paused line with the queued count.

### 2. Real adapters

`FileTaskRepository` (`crates/factory-core/src/infrastructure/repositories/file_task_repository.rs`):
- `it_should_read_a_task_record_without_a_number`: no `number` key reads as `None`.
- `it_should_find_a_saved_task_with_all_its_state` (updated with a number).

`FileClaudeUsageRepository` (`crates/factory-server/src/scheduler/file_claude_usage_repository.rs`):
- `it_should_find_the_saved_claude_usage`
- `it_should_find_nothing_if_no_usage_was_saved`
- `it_should_fail_to_find_an_unreadable_usage_file`

### 3. Below the entry point

`TaskNumber` (`crates/factory-core/src/domain/task/task_number.rs`), supports "Task numbers at creation" and "Numbering existing tasks":
- `it_should_accept_a_positive_number`, `it_should_reject_zero`
- `it_should_number_the_first_task_one`, `it_should_number_after_the_last`
- `it_should_number_unnumbered_tasks_oldest_first_after_the_highest`, `it_should_order_unnumbered_tasks_created_together_by_slug`

`ClaudeUsage` (`crates/factory-core/src/domain/agent/claude_usage.rs`), supports "Claude usage from logs":
- `it_should_read_both_windows_of_the_last_rate_limit_event`
- `it_should_read_the_written_at_as_the_reading_time`
- `it_should_read_an_unknown_status_as_allowed`
- `it_should_read_no_usage_without_any_window` (renamed), `it_should_skip_a_line_cut_short` (kept)
- `it_should_keep_a_window_the_newer_reading_lacks` (`updated_by`)

`activityRow` (`apps/desktop/src/board/activity-rows.test.ts`), supports "Compact activity":
- `should say how many findings need a decision`, `should say how many questions wait`, `should say stopped for you for another reason`
- `should badge closed and cancelled entries with their phase`, `should say moved here for a phase move`

`claudeUsageWidget` (`apps/desktop/src/board/claude-usage-widget.test.ts`), supports "Claude usage widget":
- `should show a window under 80% as normal`, `should show a window at 80% or more as high`
- `should show a rejected window as limited and say until when agents are paused`
- `should name the window that resets later if both are at their limit`
- `should show a window past its reset as reset`, `should not say agents are paused once the limit reset`
- `should say a missing window is known after the next agent run`, `should leave out the queued tasks if none wait`

`time` (`apps/desktop/src/app/time.test.ts`):
- `should say the weekday and time of a weekly reset`, `should say how long until a reset`

### 4. End to end

- `e2e-tests/tests/build-progress.spec.js` (updated step): the sidebar's Claude usage shows "5-hour window" 64% and "Weekly" with the fake agent's `seven_day`, and the top bar has no "Claude usage".
- `e2e-tests/tests/happy-path.spec.js` (added steps): the board shows "#1 Add due dates"; clicking its Activity row opens the task; once closed, Done today shows a "PR #n ↗" link.
