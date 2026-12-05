## Review

- Agents at work come from the board's tasks (`agent_running`, `phase`, `agent_started_at`) across every project, not from the scheduler's `running` (decided, Q1 a): also covers agents run outside the server; no live token counts.
- Claude usage comes from the last `rate_limit_event` five-hour window in the server's own agents' session logs (decided, Q2 a), not from Anthropic's OAuth usage endpoint: no credentials, no network.
- Usage is read on each scheduler status read (logs of running sessions) and when a session ends, kept in memory until its reset passes; not saved, not scanned from old logs at start.
- Skeleton driven by a server-side `title_pending` flag, not a board-side timer: exact on failure and for CLI-added tasks.
- `title_pending` is marked before the add/edit's `changed` is published, so the board never sees the description flash.
- Queue dialog focuses the `<dialog>` itself (opt-in `focusSelf` on `Dialog`), not a global outline removal; other dialogs unchanged.
- New/changed types: `ClaudeUsage`, `ClaudeUsageView`; `SchedulerView.claude_usage`, `TaskView.title_pending`, `Factory` (titling set); TS `ClaudeUsage`, `Task.title_pending`, `SchedulerStatus.claude_usage`.
- API: additive JSON fields `claude_usage` (`GET /scheduler`, pause/resume/move answers) and `title_pending` (task views); a failed title now publishes `changed`. No stored file change, no new dependency.
- Out of scope: `factory scheduler` text output, live token counts, weekly window, skeleton in the "Waiting on you" strip and Queue dialog rows.
- Assumptions: only the 5-hour window shown; skeleton is not clickable; other projects' agents prefixed "<project>: "; agents ordered by start, oldest first; usage percent rounded.
- Risks: usage is stale while no agent runs (by design); a usage line longer than the 256 KiB tail is missed until the next one.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types the change adds or changes
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class ClaudeUsage {
    +u32 percent
    +DateTime resets_at
    +from_log_tail(tail) Option~ClaudeUsage~
    +holds_at(now) bool
  }
  class ClaudeUsageView {
    +u32 percent
    +String resets_at
  }
  class SchedulerView {
    +Option~ClaudeUsageView~ claude_usage
  }
  class TaskView {
    +bool title_pending
  }
  class Scheduler {
    -State.claude_usage Option~ClaudeUsage~
    +status() SchedulerView
  }
  class Factory {
    -titling Arc~Mutex~HashSet~TaskKey~~~
    +with_title_pending(project, reply) Reply
  }
  Scheduler --> ClaudeUsage : notes
  ClaudeUsageView <-- ClaudeUsage : from
  SchedulerView --> ClaudeUsageView
  Factory --> TaskView : overlays
  class ClaudeUsage:::new
  class ClaudeUsageView:::new
  class SchedulerView:::changed
  class TaskView:::changed
  class Scheduler:::changed
  class Factory:::changed
```

```mermaid
---
title: Adding a task and making its title
---
sequenceDiagram
  participant Board
  participant HTTP as http/tasks add
  participant Factory
  participant Api
  participant Thread as title thread
  Board->>HTTP: POST /projects/{p}/tasks {description}
  HTTP->>Factory: execute(project, Command::Add)
  Factory->>Api: execute(project, Add)
  Factory->>Factory: mark_titling(project, slug)
  Factory->>Board: event changed(slug)
  Factory-->>HTTP: Reply::Task {title: null, title_pending: true}
  Factory->>Thread: spawn title(project, slug)
  Board->>HTTP: GET /tasks
  HTTP-->>Board: task with title_pending true (skeleton)
  Thread->>Api: execute(project, Command::Title{slug})
  alt title stored
    Api-->>Thread: Reply::Task {title}
    Thread->>Board: event changed(slug)
  else agent fails
    Api-->>Thread: Err(ApiError)
    Thread->>Thread: unmark_titling, eprintln
    Thread->>Board: event changed(slug)
  end
  Thread->>Thread: unmark_titling(project, slug)
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/agent/claude_usage.rs
/// Claude's five-hour usage, as the last `rate_limit_event` of a session log says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaudeUsage {
    /// `utilization` × 100, rounded.
    pub percent: u32,
    pub resets_at: DateTime<Utc>,
}

impl ClaudeUsage {
    /// From the last line of `tail` with `type` `rate_limit_event` and a
    /// `rate_limit_info.unifiedWindows.five_hour` holding `utilization` and
    /// `resetsAt`; lines that are not JSON (one cut short) are skipped.
    pub fn from_log_tail(tail: &str) -> Option<Self>;
    /// Whether it still says something at `now`: its reset is later.
    pub fn holds_at(&self, now: DateTime<Utc>) -> bool;
}
```

```rust
// crates/factory-core/src/views/claude_usage_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaudeUsageView {
    pub percent: u32,
    /// RFC 3339 UTC with `Z`.
    pub resets_at: String,
}

impl From<ClaudeUsage> for ClaudeUsageView;
```

```rust
// crates/factory-core/src/views/scheduler_view.rs
pub struct SchedulerView {
    // …existing fields…
    /// Claude's five-hour usage as the agents' logs last said it, until it resets.
    #[serde(default)]
    pub claude_usage: Option<ClaudeUsageView>,
}
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // …existing fields…
    /// Whether the server's title agent is making the task's title now.
    /// Only the server fills it in.
    #[serde(default)]
    pub title_pending: bool,
}
```

```rust
// crates/factory-server/src/scheduler/mod.rs
/// How much of the end of a session log is read for Claude's usage.
const CLAUDE_USAGE_TAIL_BYTES: u64 = 256 * 1024;

struct State {
    // …existing fields…
    /// The usage the agents' logs last said.
    claude_usage: Option<ClaudeUsage>,
}

impl Scheduler {
    // private helpers
    /// Reads the end of each log and keeps the last usage one says.
    fn note_claude_usage(&self, logs: &[PathBuf]);
    /// The usage kept, while it holds at `self.now()`.
    fn claude_usage(&self) -> Option<ClaudeUsageView>;
}
```

```rust
// crates/factory-server/src/factory.rs
pub struct Factory {
    api: Api,
    events: EventBus,
    /// The tasks whose title the title agent is making now.
    titling: Arc<Mutex<HashSet<TaskKey>>>,
}

impl Factory {
    /// The task views of a task, project tasks or board reply, each with
    /// `title_pending` set while its title is being made. `project` names
    /// the project of the first two.
    pub fn with_title_pending(&self, project: &str, reply: Reply) -> Reply;
    // private helpers
    fn mark_titling(&self, project: &ProjectSelector, task: &str);
    fn unmark_titling(&self, project: &ProjectSelector, task: &str);
}
```

```rust
// crates/factory-server/src/http/tasks.rs
/// A query whose task views carry the problems the scheduler recorded and
/// whether their title is being made. (Renamed from `ask_with_problems`.)
async fn ask_with_server_fields(
    factory: Factory,
    scheduler: Scheduler,
    project: ProjectSelector,
    query: Query,
) -> Answer;
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_app_agent.rs  (test support)
impl InMemoryAppAgent {
    /// Answers `answer` only once `release` is called; until then `ask` waits.
    pub fn holding(answer: &str) -> Self;
    pub fn release(&self);
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface ClaudeUsage {
  percent: number;
  resets_at: string;
}
export interface Task {
  // …existing fields…
  /** Whether the title agent is making the title now; absent from older servers. */
  title_pending?: boolean;
}
export interface SchedulerStatus {
  // …existing fields…
  /** Absent from older servers. */
  claude_usage?: ClaudeUsage | null;
}
```

```ts
// apps/desktop/src/board/task-text.ts
/** "<title> · <phase> · <elapsed>" per task of every project with an agent running, oldest start first, "<project>: " before another project's. */
export function agentsAtWork(projects: readonly ProjectBoard[], current: string, now: Date): string[];
/** "Claude usage: <n>% · resets <time>", or undefined when unknown or past its reset. */
export function claudeUsageText(usage: ClaudeUsage | null | undefined, now: Date): string | undefined;
/** Whether the card shows the skeleton: no title, and title_pending true. */
export function isTitlePending(task: Task): boolean;
// removed: inProgressSummary
```

```ts
// apps/desktop/src/app/useBoard.ts
/** What the scheduler is doing, read again whenever the factory changes and every WATCH_EVERY_MS while any task is at work. */
export function useScheduler(): Loaded<SchedulerStatus>;
```

```tsx
// apps/desktop/src/board/Board.tsx  (private components, after Board)
function AgentsAtWork({ projects, current }: { projects: ProjectBoard[]; current: string }): JSX.Element;
function ClaudeUsageLabel({ usage }: { usage: ClaudeUsage | null | undefined }): JSX.Element | null;

// apps/desktop/src/board/TaskCard.tsx  (private component, after TaskCard)
function TitlePendingCard(): JSX.Element; // <article aria-busy> spinner + "Naming the task…"

// apps/desktop/src/dialogs/Dialog.tsx
interface Props {
  // …existing props…
  /** Focus the dialog itself on open (tabIndex -1, no outline), for dialogs with no field to type in. */
  focusSelf?: boolean;
}
```

## Call Stack

**Scheduler status (`GET /scheduler`, pause, resume, move)**
1. `Scheduler::status()` → `self.queue()?` (unchanged).
2. Under the lock: `logs = state.runs.iter().filter_map(|run| run.log.clone())`; lock dropped.
3. `self.note_claude_usage(&logs)` → per log `text_files::tail(log, CLAUDE_USAGE_TAIL_BYTES)` → `ClaudeUsage::from_log_tail(&tail)`; last `Some` replaces `state.claude_usage` (read errors ignored).
4. `SchedulerView { claude_usage: self.claude_usage(), .. }` → `state.claude_usage.filter(|u| u.holds_at(self.now())).map(ClaudeUsageView::from)`.

**Session ends**
1. `Scheduler::session_ended(key)` → `self.set_session(key, None)` returns the previous log.
2. `self.note_claude_usage(&[log])` (outside the state lock).

**Add / edit**
1. `http::tasks::add|edit` → `Factory::execute(project, Command::Add|Edit)` → `api.execute`.
2. When `titled_again` and the reply's task has `title: None`: `mark_titling(project, slug)`, reply overlaid with `title_pending: true`.
3. `announce(..)` publishes `changed`; `title_soon(project, reply)` spawns `title(project, slug)`.
4. `Factory::title` → `mark_titling` → `execute(project, Command::Title{task})` → `unmark_titling`; on `Err`: `eprintln!` and publish `changed` for the task.
5. `title_untitled` (server start) calls `title` per task, so each is pending only while asked.

**Task reads**
1. `http::tasks::{list, status}` → `ask_with_server_fields(factory, scheduler, project, query)` → `factory.query` → `scheduler.with_problems(&name, reply)` → `factory.with_title_pending(&name, reply)`.
2. `http::projects` `GET /tasks` → same, with `""` (board views carry their project name).

**Board**
1. `Board` → `useScheduler()` (watching while `status.running.length > 0`) → `<AgentsAtWork projects current={project.name} />` → `agentsAtWork(projects, current, useNow())`.
2. `<ClaudeUsageLabel usage={status?.claude_usage} />` → `claudeUsageText(usage, useNow())`.
3. `TaskCard` → `isTitlePending(task)` ? `<TitlePendingCard />` : existing card.
4. `QueueDialog` → `<Dialog focusSelf …>` → effect: `showModal()` then `dialog.focus()`; CSS `.dialog:focus { outline: none }`.

## Test Plan

**1. Through the entry point**

Rust, `crates/factory-server/src/http/tests.rs`:
- `it_should_answer_an_add_with_the_title_pending` — POST add with a held title agent answers `title: null`, `title_pending: true`; `GET /projects/-/tasks/{t}`, `GET /projects/-/tasks` and `GET /tasks` show `title_pending: true` (existing `it_should_title_an_added_task_soon_after` updated: answer has `title_pending: true`, later GET `false`).
- `it_should_clear_the_title_pending_once_the_title_is_stored` — after release, GET shows the title and `title_pending: false`.
- `it_should_clear_the_title_pending_and_publish_a_change_if_the_title_fails` — failing agent: two `changed` events, GET shows `title: null`, `title_pending: false`.
- `it_should_answer_an_edit_with_the_title_pending` — edit with new description answers `title_pending: true` (existing `it_should_title_an_edited_task_again` updated accordingly).
- `it_should_not_mark_the_title_pending_if_an_edit_keeps_the_title` — edit with the same description answers the kept title and `title_pending: false`; agent not asked.

Rust, `crates/factory-server/src/scheduler/tests.rs`:
- `it_should_report_the_claude_usage_an_agent_at_work_printed` — a session that writes a five-hour `rate_limit_event` (0.64) and waits: status `claude_usage == Some({64, "2026-12-04T19:30:00Z"})`.
- `it_should_report_the_latest_claude_usage_of_a_log` — 0.42 then 0.43 → percent 43.
- `it_should_keep_the_claude_usage_after_the_session_ends` — session writes the line and ends; idle status still has it.
- `it_should_report_no_claude_usage_once_it_resets` — clock at the reset time: `claude_usage: None`.
- `it_should_keep_the_last_claude_usage_if_a_log_says_none` — a second session without a usage event leaves the first one's.
- Existing status tests: expected views gain `claude_usage: None`.

Frontend, `apps/desktop/src/board/Board.test.tsx`:
- `it("should show each agent at work across every project in the top bar")` — "Queue fix · building · 12 min", "yarrtube: Fix dates · planning · 3 min".
- `it("should say no agent is at work")`.
- `it("should show no task counts in the top bar")` (replaces "should count the tasks in progress by phase…").
- `it("should show the agents first, then the usage, the queue, the project menu and the actions")` (replaces the status-first order test).
- `it("should show the Claude usage in the top bar")` — "Claude usage: 64% · resets 18:00".
- `it("should not show the Claude usage once it has reset")`.

Frontend, `apps/desktop/src/board/TaskCard.test.tsx`:
- `it("should show a skeleton while the title is being made")` — "Naming the task…", no description, no "Start planning".
- `it("should show the description if the title is not being made")` — untitled, `title_pending` false or absent.

Frontend, `apps/desktop/src/dialogs/QueueDialog.test.tsx`:
- `it("should open with the focus on the dialog, not on a row")` — the "Queue" dialog has focus; no "Move … up/down" button has it.

Frontend, `apps/desktop/src/app/useBoard.test.ts`:
- `it("should read the scheduler again every 5 seconds while an agent is at work")`.
- `it("should not read the scheduler on a timer while no agent is at work")`.

**3. Below the entry point**

Rust, `crates/factory-core/src/domain/agent/claude_usage.rs`:
- `it_should_read_the_five_hour_usage_of_the_last_rate_limit_event` — two events → the last, percent rounded (0.645 → 65).
- `it_should_read_no_usage_without_a_five_hour_window` — `rate_limit_event` without `unifiedWindows`, other line types → None.
- `it_should_skip_a_line_cut_short` — tail starting mid-line still finds the event.

Frontend, `apps/desktop/src/board/task-text.test.ts`:
- `it("should list the agents at work oldest first, naming other projects")`.
- `it("should leave out the elapsed time of an agent whose start is not known")`.
- `it("should say the Claude usage and when it resets")` — today "18:00", another day "6 Dec 02:00".
- `it("should say nothing of the Claude usage when unknown or reset")`.

**4. End to end** (`e2e-tests/tests/`)
- `titles.spec.js` › "the board shows a task by the title the agent made": step added — with the title held, the Backlog card shows "Naming the task…" and not the description; once released, the titled card.
- `build-progress.spec.js` (agent building): steps added — top bar shows "<title> · building" while the agent works and "Claude usage: 64% · resets <time>" from the fake agent's usage event.
