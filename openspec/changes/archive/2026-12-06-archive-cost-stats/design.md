## Review

- Each task stores its agents' cost and agent time by phase in `task.json` (`usage`), added when each session ends and backfilled once at server start; the Archive, its sorts and a new stats route read only task records: e.g. `factory list --archived --sort cost` prints `2026-12-01  merged    PR #41   3 h 10 m  $31.20   pin-todos  Pin todos`, and `GET …/archive/stats` answers `{tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase}`.
- Decided (Q1): "Took" is agent time, the summed duration of the task's agent sessions, not wall clock nor wall clock minus blocked time.
- Decided (Q2): stats cover tasks closed or cancelled in the last 30 local days, today included, whole cost, cancelled included; tiles are tasks merged, spent, median agent time, median per task; no "median to merge".
- Decided (Q4): the layout follows the attached artboard screenshot, with "median agent time" in place of its "median to merge".
- Stored on the task, not a cache file nor read from logs per request; a record without `usage` means "not computed yet": a session end leaves it alone and the start-up backfill computes it from the logs, so a session is never counted twice.
- Revise counts as review (five buckets as the brief lists); the title agent is not counted; a session with no `result` line costs 0, one with no `session-ended` entry adds no time.
- Group headers and a month without year come only under "Newest first"; "Most expensive" and "Longest" are one flat list, not grouped by week.
- New types: `TaskUsage`, `PhaseUsage`, `Task.usage`, `ArchiveSort`, `ArchiveStats`, `ArchiveFinderApi::stats`, `TaskUsageRecorder`, `Command::BackfillUsage`, `Query::ArchiveStats`, `ArchiveStatsView`; TS `ArchiveSort`, `ArchiveStats`, `Factory.archiveStats`, `useArchiveStats`, `ArchiveAside`, `TopBarLinks`, `ui/{StatTile, CostBar, FilterChips, SearchField, GroupedTable, OutcomeBadge}`.
- API: `sort` on `GET /projects/{p}/archive` and `factory list --archived --sort`; rows gain `cost_usd`, `agent_seconds`; new `GET /projects/{p}/archive/stats`; stored: `task.json` gains optional `usage`. Out of scope: usage in `factory status`/task view, a CLI stats verb, phase chip colours and the shared link style (task 28: the PR column keeps `PullRequestLink`).
- Assumed: median agent time is over every ended task like median per task; rows keep the task number before the title (the artboard predates numbers); group count and cost are over the rows listed; switching project in the Archive stays on the Archive; the archived task screen is the normal task screen, so item 9 is a verification check, not code.
- Risks: an agent still running from a previous server when a new one starts could end between the backfill and its own record and be missed; the e2e fake agent's new `result` line changes every e2e task's usage.
- Decided in verification: the design now names what the code needed and the first design left out: `TaskRepository::slugs` (so unreadable records are backfilled and their error said, not skipped), a backfill that goes on past a failed task, a session with no log costing 0 rather than failing, and the project query on the stats route as on the archive route.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Usage and archive types
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  class Task {
    +usage: Option~TaskUsage~
    +with_session_usage(phase, cost_micros, seconds) Task
    +with_usage(usage) Task
  }
  class TaskUsage {
    +planning, building, verification, publishing, review: PhaseUsage
    +with_session(phase, cost_micros, seconds) TaskUsage
    +from_timeline(timeline) TaskUsage
  }
  class PhaseUsage {
    +cost_micros: u64
    +seconds: u64
  }
  class ArchiveSort {
    Newest
    Cost
    Longest
  }
  class ArchivePage {
    +sort() ArchiveSort
  }
  class Archive {
    +of(tasks, today, page) Archive
  }
  class ArchiveStats {
    +of(tasks, today) ArchiveStats
  }
  class ArchiveFinder {
    +find(page) Archive
    +stats() ArchiveStats
  }
  class TaskUsageRecorder {
    +unrecorded() Vec~TaskSlug~
    +backfill(slug) Task
  }
  class TaskRunner
  Task --> TaskUsage
  TaskUsage --> PhaseUsage
  ArchivePage --> ArchiveSort
  Archive ..> ArchivePage
  ArchiveFinder --> Archive
  ArchiveFinder --> ArchiveStats
  ArchiveStats ..> TaskUsage
  TaskUsageRecorder ..> Task
  TaskRunner ..> Task
  class Task:::changed
  class TaskUsage:::new
  class PhaseUsage:::new
  class ArchiveSort:::new
  class ArchivePage:::changed
  class Archive:::changed
  class ArchiveStats:::new
  class ArchiveFinder:::changed
  class TaskUsageRecorder:::new
  class TaskRunner:::changed
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/phase_usage.rs
/// What the agent sessions of one phase spent.
pub struct PhaseUsage {
    pub cost_micros: u64,
    pub seconds: u64,
}
```

```rust
// crates/factory-core/src/domain/task/task_usage.rs
/// What agents spent on a task, by the phase they worked in. Stored in
/// `task.json` as `usage`; every bucket defaults to zero.
pub struct TaskUsage {
    pub planning: PhaseUsage,
    pub building: PhaseUsage,
    pub verification: PhaseUsage,
    pub publishing: PhaseUsage,
    pub review: PhaseUsage,
}

impl TaskUsage {
    /// One more session in `phase`'s bucket: revise counts as review;
    /// backlog, ready-to-build, merging, closed and cancelled add nothing.
    pub fn with_session(self, phase: Phase, cost_micros: u64, seconds: u64) -> Self;
    /// Every session of the timeline: its usage's cost (none = 0) and its
    /// seconds (none = 0), in the phase its log's name says.
    pub fn from_timeline(timeline: &Timeline) -> Self;
    /// Bucket by bucket.
    pub fn plus(self, other: &TaskUsage) -> Self;
    pub fn cost_micros(&self) -> u64;
    pub fn seconds(&self) -> u64;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
pub struct Task {
    // … existing fields …
    /// What agents spent on it. None in records stored before usage, until
    /// the start-up backfill fills it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<TaskUsage>,
}

impl Task {
    // `create` starts with `Some(TaskUsage::default())`.
    /// Not a move. Adds a session to its phase; a task with no usage yet
    /// is left to the backfill.
    pub fn with_session_usage(self, phase: Phase, cost_micros: u64, seconds: u64) -> Self;
    /// Not a move.
    pub fn with_usage(self, usage: TaskUsage) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/archive_sort.rs
/// How the archived list is ordered. Wire names: newest, cost, longest.
pub enum ArchiveSort {
    Newest,
    Cost,
    Longest,
}

impl ArchiveSort {
    pub const ALL: [ArchiveSort; 3];
    /// "unknown sort '<value>'; expected one of: newest, cost, longest".
    pub fn parse(value: &str) -> Result<Self, ValidationError>;
    pub fn as_str(self) -> &'static str;
}
```

```rust
// crates/factory-core/src/domain/task/archive_page.rs
impl ArchivePage {
    /// As before; `sort` None = Newest, an unknown one fails as `ArchiveSort::parse`.
    pub fn new(
        search: Option<&str>,
        outcome: Option<&str>,
        sort: Option<&str>,
        offset: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Self, ValidationError>;
    pub fn sort(&self) -> ArchiveSort;
}
```

```rust
// crates/factory-core/src/domain/task/archive.rs
impl Archive {
    /// As before, ordered by `page.sort()`: newest `ended_at`, highest
    /// cost or most agent seconds first; ties newest `ended_at`, then slug.
    pub fn of(tasks: Vec<Task>, start_of_today: DateTime<Utc>, page: &ArchivePage) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/archive_stats.rs
/// Days the stats look back, today included.
pub const STATS_DAYS: i64 = 30;

/// What the tasks that ended in the last 30 days spent.
pub struct ArchiveStats {
    pub tasks_merged: usize,
    pub spent_micros: u64,
    pub median_seconds: Option<u64>,
    pub median_cost_micros: Option<u64>,
    pub by_phase: TaskUsage,
}

impl ArchiveStats {
    /// Tasks ended at or after `start_of_today` - 29 days; medians over
    /// all of them, the mean of the middle two on an even count (rounded
    /// down), None with none.
    pub fn of(tasks: &[Task], start_of_today: DateTime<Utc>) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/mod.rs
pub mod archive_sort;
pub mod archive_stats;
pub mod phase_usage;
pub mod task_usage;
```

```rust
// crates/factory-core/src/domain/task_log/session_usage.rs
/// How much of the end of a session log is read for what the session
/// used (moved from timeline_finder.rs).
pub const USAGE_TAIL_BYTES: u64 = 256 * 1024;
```

```rust
// crates/factory-core/src/domain/services/archive_finder.rs
pub trait ArchiveFinderApi: Send + Sync {
    fn find(&self, page: &ArchivePage) -> Result<Archive, TaskError>;
    /// The stats of the tasks ended in the last 30 days, as of the clock's today.
    fn stats(&self) -> Result<ArchiveStats, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_usage_recorder.rs
pub struct TaskUsageRecorder {
    tasks: Arc<dyn TaskRepository>,
    timelines: TimelineFinder,
}

impl TaskUsageRecorder {
    pub fn new(tasks: Arc<dyn TaskRepository>, timelines: TimelineFinder) -> Self;
}

pub trait TaskUsageRecorderApi: Send + Sync {
    /// The project's tasks stored without usage, and those whose record
    /// cannot be read, so that backfilling them says why.
    fn unrecorded(&self) -> Result<Vec<TaskSlug>, TaskError>;
    /// Fills the task's usage from its logs unless it has one; the task as
    /// stored. The caller holds the task's lock.
    fn backfill(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_task_repository.rs
pub trait TaskRepository {
    // … existing methods …
    /// The slug of every task directory, whether its record can be read or not.
    fn slugs(&self) -> anyhow::Result<Vec<TaskSlug>>;
}
```

```rust
// crates/factory-core/src/domain/services/task_runner.rs
impl TaskRunner {
    /// Under the task's lock, adds the ended session to the task's usage:
    /// its log's result cost (none, or no log = 0) and `seconds`, in `started.phase`.
    fn record_usage(&self, started: &Task, log: &Path, seconds: u64) -> Result<(), TaskError>;
}
// log_session_end returns the seconds it logged: Result<u64, TaskError>.
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields …
    pub usage_recorder: TaskUsageRecorder,
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing variants …
    /// Fills the usage of the project's tasks stored without one. Not a CLI verb.
    BackfillUsage,
}
```

```rust
// crates/factory-core/src/api/commands.rs
/// Backfills each unrecorded task under its own lock; answers the task list.
/// One that fails does not stop the others; the first failure is the error.
fn backfill_usage(services: &Services) -> Result<Reply, ApiError>;
```

```rust
// crates/factory-core/src/api/query.rs
pub enum Query {
    // … existing variants …
    Archive {
        search: Option<String>,
        outcome: Option<String>,
        sort: Option<String>,
        offset: Option<u32>,
        limit: Option<u32>,
    },
    /// The project's archive stats over the last 30 days.
    ArchiveStats,
}
```

```rust
// crates/factory-core/src/api/queries.rs
fn archive(
    services: &Services,
    search: Option<String>,
    outcome: Option<String>,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<ArchiveView, ApiError>;
fn archive_stats(services: &Services) -> Result<ArchiveStatsView, ApiError>;
```

```rust
// crates/factory-core/src/api/reply.rs
pub enum Reply {
    // … existing variants …
    ArchiveStats(ArchiveStatsView),
}
// views! { …, ArchiveStats(ArchiveStatsView) }
```

```rust
// crates/factory-core/src/views/micro_dollars.rs
/// Serde for micro-dollars as dollars (moved out of timeline_view.rs).
pub fn serialize<S: Serializer>(micros: &u64, serializer: S) -> Result<S::Ok, S::Error>;
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error>;
/// "$31.20".
pub fn dollars_text(micros: u64) -> String;
/// The same for `Option<u64>`, None as null.
pub mod option;
```

```rust
// crates/factory-core/src/views/archive_view.rs
pub struct ArchiveView {
    // … tasks, counts, more, offset …
    /// The sort asked for, to say it in the `more:` line. Not sent.
    #[serde(skip)]
    pub sort: String,
}

pub struct ArchivedTaskView {
    // … existing fields …
    #[serde(with = "micro_dollars")]
    pub cost_usd: u64,
    pub agent_seconds: u64,
}

impl ArchiveView {
    pub fn new(archive: Archive, offset: usize, sort: ArchiveSort) -> Self;
}
/// `<date>  <outcome:9> <PR:8> <took:9> <cost:8> <slug>[  <title>]`, then
/// `more: factory list --archived[ --sort <s>] --offset <n>`.
pub fn took_text(seconds: u64) -> String; // "-", "<1 m", "40 m", "3 h 10 m"
```

```rust
// crates/factory-core/src/views/archive_stats_view.rs
pub struct ArchiveStatsView {
    pub tasks_merged: usize,
    #[serde(with = "micro_dollars")]
    pub spent_usd: u64,
    pub median_agent_seconds: Option<u64>,
    /// Dollars, or null.
    #[serde(with = "micro_dollars::option")]
    pub median_cost_usd: Option<u64>,
    pub cost_by_phase: CostByPhaseView,
}

pub struct CostByPhaseView {
    #[serde(with = "micro_dollars")] pub planning: u64,
    #[serde(with = "micro_dollars")] pub building: u64,
    #[serde(with = "micro_dollars")] pub verification: u64,
    #[serde(with = "micro_dollars")] pub publishing: u64,
    #[serde(with = "micro_dollars")] pub review: u64,
}

impl From<ArchiveStats> for ArchiveStatsView;
// Display: one `key: value` line per field, dollars as "$31.20".
```

```rust
// crates/factory-server/src/http/dto.rs
pub struct RequestQuery {
    // … existing fields …
    /// `GET …/archive`: newest, cost or longest.
    #[serde(default)]
    pub sort: Option<String>,
}
```

```rust
// crates/factory-server/src/http/projects.rs
/// `GET /projects/{p}/archive/stats`.
pub async fn archive_stats(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError>;
// http/mod.rs: .route("/projects/{project}/archive/stats", get(projects::archive_stats))
```

```rust
// crates/factory-server/src/factory.rs
impl Factory {
    /// Backfills the usage of every project's tasks stored without one.
    /// Failures are said on the error stream. Blocks until done.
    pub fn backfill_usage(&self);
}
// server.rs: factory.backfill_usage() right after factory.number_tasks(), before the scheduler is spawned.
```

```rust
// crates/factory-cli/src/cli/list.rs
pub fn run_archived(
    client: &Client,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<ArchiveView, CliError>;
// cli/mod.rs: List { …, #[arg(long, requires = "archived")] sort: Option<String> }
// http_transport.rs: Query::Archive adds `sort` to the query; Query::ArchiveStats → GET …/archive/stats.
```

```ts
// apps/desktop/src/api/factory.ts
export type ArchiveSort = "newest" | "cost" | "longest";

export interface ArchivedTask {
  // … existing fields …
  cost_usd: number;
  agent_seconds: number;
}

export interface ArchiveQuery {
  // … existing fields …
  sort?: ArchiveSort;
}

export interface CostByPhase {
  planning: number;
  building: number;
  verification: number;
  publishing: number;
  review: number;
}

export interface ArchiveStats {
  tasks_merged: number;
  spent_usd: number;
  median_agent_seconds: number | null;
  median_cost_usd: number | null;
  cost_by_phase: CostByPhase;
}

export interface Factory {
  // … existing methods …
  /** The project's archive stats over the last 30 days. */
  archiveStats(project: string): Promise<ArchiveStats>;
}
```

```ts
// apps/desktop/src/api/fake-task.ts
/** Cost and agent seconds by bucket, summed from the fake's sessions; revise counts as review. */
export function usageOf(fake: FakeTask): { costUsd: number; agentSeconds: number; byPhase: CostByPhase };
/** The archived list of `tasks` as the factory answers it, sorted by `query.sort`. */
export function archiveOf(tasks: readonly FakeTask[], query: ArchiveQuery, now: Date): Archive;
/** The stats of the tasks ended in the 30 local days up to `now`. */
export function archiveStatsOf(tasks: readonly FakeTask[], now: Date): ArchiveStats;
```

```ts
// apps/desktop/src/app/useArchive.ts
export function useArchive(project: string, search: string, outcome: ArchiveOutcome | undefined, sort: ArchiveSort): ArchiveList;
```

```ts
// apps/desktop/src/app/useArchiveStats.ts
/** Reads the project's archive stats once per project. */
export function useArchiveStats(project: string): Loaded<ArchiveStats>;
```

```ts
// apps/desktop/src/archive/archive-groups.ts
export interface ArchiveGroup {
  readonly heading: string;
  readonly tasks: readonly ArchivedTask[];
  /** The summed cost of the tasks listed. */
  readonly costUsd: number;
}
/** As before; a month of `now`'s year is named without its year. */
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[];
/** "This week · 6 tasks · $164". */
export function groupHeading(group: ArchiveGroup): string;
/** "✓ Merged" | "✕ Cancelled" | "✕ PR closed". */
export function outcomeText(outcome: ArchiveOutcome): string;
/** "Thu 4 Dec" this week and last, "18 Nov" before, "4 Nov 2025" another year. */
export function closedDate(closedAt: string, now: Date): string;
```

```ts
// apps/desktop/src/archive/archive-text.ts
/** "—", "<1 m", "40 m", "3 h 10 m", "4 h 05 m". */
export function tookText(seconds: number | null): string;
/** "$897", "$1,204": whole, rounded. */
export function wholeDollars(usd: number): string;
```

```ts
// apps/desktop/src/archive/cost-shares.ts
export interface CostShare {
  readonly phase: "planning" | "building" | "verification" | "publishing" | "review";
  readonly label: string;
  /** Of the total, 0–1, for the bar. */
  readonly fraction: number;
  /** Rounded whole percent, for the legend. */
  readonly percent: number;
}
/** Pipeline order, phases with no cost left out; [] when nothing was spent. */
export function costShares(byPhase: CostByPhase): readonly CostShare[];
```

```tsx
// apps/desktop/src/ui/StatTile.tsx
/** A big value over a small muted label. */
export function StatTile({ value, label }: { value: string; label: string }): JSX.Element;
```

```tsx
// apps/desktop/src/ui/CostBar.tsx
/** A stacked bar and its legend, each part in `--phase-<id>-text`. */
export function CostBar({ shares, label }: { shares: readonly CostShare[]; label: string }): JSX.Element;
```

```tsx
// apps/desktop/src/ui/FilterChips.tsx
export interface Chip<T> { readonly name: string; readonly value: T; readonly count?: number }
/** A group of neutral chips, exactly one pressed. */
export function FilterChips<T>({ label, chips, selected, onSelect }: { label: string; chips: readonly Chip<T>[]; selected: T; onSelect(value: T): void }): JSX.Element;
```

```tsx
// apps/desktop/src/ui/SearchField.tsx
export function SearchField({ label, placeholder, value, onChange }: { label: string; placeholder: string; value: string; onChange(value: string): void }): JSX.Element;
```

```tsx
// apps/desktop/src/ui/GroupedTable.tsx
export interface TableColumn { readonly name: string; readonly align?: "start" | "end" }
export interface TableGroup { readonly key: string; readonly heading?: ReactNode; readonly rows: readonly { key: string; cells: readonly ReactNode[] }[] }
/** A card table: column headers, then each group as a row group under its heading row (none when `heading` is absent). */
export function GroupedTable({ label, columns, groups }: { label: string; columns: readonly TableColumn[]; groups: readonly TableGroup[] }): JSX.Element;
```

```tsx
// apps/desktop/src/ui/OutcomeBadge.tsx
/** "✓ Merged" in `--running`, "✕ Cancelled" / "✕ PR closed" muted. */
export function OutcomeBadge({ outcome }: { outcome: ArchiveOutcome }): JSX.Element;
```

```tsx
// apps/desktop/src/board/TopBarLinks.tsx
/** The project menu, Archive, Settings and New task: the right of every top bar. */
export function TopBarLinks({ projects, current, scheduler, onProject }: { projects: ProjectBoard[]; current: string; scheduler: SchedulerStatus | null; onProject(name: string): void }): JSX.Element;
```

```tsx
// apps/desktop/src/archive/ArchiveAside.tsx
/** "Last 30 days" tiles, "Where the money went" and "How it works". */
export function ArchiveAside({ project }: { project: string }): JSX.Element;
```

```tsx
// apps/desktop/src/archive/ArchiveScreen.tsx
export function ArchiveScreen({ projects, onProject }: { projects: ProjectBoard[]; onProject(name: string): void }): JSX.Element;
// App.tsx: <ArchiveScreen projects={projects} onProject={setProjectName} />
```

```js
// e2e-tests/fakes/agent.mjs
// Every session that does its phase's work ends by printing
// {"type":"result","subtype":"success","total_cost_usd":1.5,"usage":{"output_tokens":1000,"cache_creation_input_tokens":2000}}.
```

## Call Stack

Session end:
- `TaskRunner::run_phase` → `agents.run(&session)` → `log_session_end(&started, &session.log, exit, started_at)` → `seconds` → `record_usage(&started, &session.log, seconds)`
  - `locks.acquire(slug)` → `finder.find(slug)` → `text_files::tail(log, USAGE_TAIL_BYTES)` (no log: empty) → `SessionUsage::from_log_tail(&tail)` → `cost_micros` (none = 0)
  - `task.with_session_usage(started.phase, cost_micros, seconds)` → `TaskUsage::with_session` (no-op when `usage` is None) → `tasks.save(&task)`
- then `settle(…)` as before.

Backfill at start:
- `server::start` → `factory.number_tasks()` → `factory.backfill_usage()` → per project `execute(&selector, Command::BackfillUsage)` → `commands::backfill_usage(services)` → `usage_recorder.unrecorded()` (`tasks.slugs()`, kept when `tasks.find` has no usage or fails) → per slug `services.lock(&slug)` → `usage_recorder.backfill(&slug)` → `timelines.find(&slug)` → `TaskUsage::from_timeline(&timeline)` → `task.with_usage(usage)` → `tasks.save`. Then the scheduler is spawned.

Archived list:
- `GET /projects/{p}/archive?sort=cost` / `factory list --archived --sort cost` → `Query::Archive { search, outcome, sort, offset, limit }` → `queries::archive` → `ArchivePage::new(…, sort.as_deref(), …)?` → `services.archive.find(&page)` → `Archive::of(tasks, today, &page)` (sort key from `task.usage`) → `ArchiveView::new(archive, page.offset(), page.sort())` → `ArchivedTaskView { cost_usd: usage.cost_micros(), agent_seconds: usage.seconds() }` (None usage = 0).

Stats:
- `GET /projects/{p}/archive/stats` → `projects::archive_stats` → `selector(project, &query)` → `run_blocking` → `Query::ArchiveStats` → `queries::archive_stats` → `services.archive.stats()` → `ArchiveStats::of(&tasks.list()?, clock.start_of_today())` → `ArchiveStatsView::from`.

Archive screen:
- `App` → `<ArchiveScreen projects onProject>` → header: "‹ Board", "Archive", hint, `<TopBarLinks>` (with `useScheduler`).
- `useArchive(project, search, outcome, sort)` → `factory.archive(project, { search, outcome, sort, offset, limit })` → sort `newest`: `archiveGroups(tasks, now)` → `GroupedTable` groups with `groupHeading`; other sorts: one group with no heading → cells: title button, `OutcomeBadge`, `PullRequestLink` or "—", `tookText`, `dollars`, `closedDate`.
- `<ArchiveAside project>` → `useArchiveStats(project)` → `factory.archiveStats(project)` → four `StatTile`s (`wholeDollars`, `tookText`) → `costShares(cost_by_phase)` → `CostBar` or "Nothing spent in the last 30 days." → "How it works".

Fake:
- `FakeFactory.archive(project, query)` → `archiveOf(tasks, query, now())` with `usageOf`; `FakeFactory.archiveStats(project)` → `archiveStatsOf(tasks, now())`.

## Test Plan

### 1. Through the entry point

Core tests are in `crates/factory-core/src/api/tests.rs`, clock fixed at 2026-01-01T00:00Z.

Usage recorded at session end (run through `Command::Run` as the session tests there do):
- `it_should_record_a_sessions_cost_and_time_on_its_task`: a planning agent whose log ends with a `result` of 1.04, clock moved 300 s → stored `usage.planning` `{1040000, 300}`, other buckets zero.
- `it_should_count_a_revise_session_as_review`: revise session of 120 s costing 0.50 → `usage.review` `{500000, 120}`.
- `it_should_record_time_without_cost_if_the_log_has_no_result`: building log with no `result` → `usage.building` `{0, seconds}`.
- `it_should_leave_usage_to_the_backfill_if_the_task_has_none`: task stored with `usage: None` → still None after the session.
- `it_should_start_a_new_task_with_zero_usage`: `Command::Add` → stored `usage` is every bucket zero.

Backfill (`Command::BackfillUsage`):
- `it_should_backfill_usage_from_the_logs_of_a_task_stored_without_one`: two planning logs with results 1.50 and 2.73, `session-ended` 300 and 420 s, a revise log with result 0.40 and 60 s → `planning {4230000, 720}`, `review {400000, 60}`.
- `it_should_backfill_a_session_without_a_result_or_an_end_at_nothing`: a log with no `result` and no `session-ended` → zero bucket, `usage` Some.
- `it_should_leave_a_task_with_usage_as_it_is`: task with usage and logs → unchanged.

Cost, time and sort in the archived list:
- `it_should_list_the_archived_tasks_with_their_cost_and_agent_time`: archived task with usage in two buckets → `cost_usd` and `agent_seconds` summed; a task with `usage` None → 0 and 0.
- `it_should_sort_the_archive_by_cost`: costs 5, 40, 12 → 40, 12, 5; tie → closed later first.
- `it_should_sort_the_archive_by_agent_time`: 600, 11400, 3000 → 11400, 3000, 600.
- `it_should_fail_to_list_the_archive_if_sort_is_unknown`: `cheapest` → `invalid-input` "unknown sort 'cheapest'; expected one of: newest, cost, longest".

Archive stats (`Query::ArchiveStats`):
- `it_should_sum_what_the_tasks_ended_in_the_last_30_days_spent`: the spec's "Last 30 days" tasks plus one in flight → `tasks_merged` 3, spent 60, by phase with revise in review.
- `it_should_take_the_median_agent_time_and_cost_of_ended_tasks`: odd (3000, $12) and even (1800, $8.5) counts.
- `it_should_answer_no_medians_if_no_task_ended_in_30_days`: zeros and nulls.

Server start (`crates/factory-server/src/factory.rs`):
- `it_should_backfill_the_usage_of_every_project`: two projects each with a task stored without usage and a session log → both filled.

CLI (`crates/factory-cli/src/cli/list.rs`, then `crates/factory-cli/tests/exit_codes.rs`; `views/archive_view.rs` text tests updated):
- `it_should_list_the_archived_tasks_as_text` (updated): the two lines of the spec scenario, with took and cost.
- `it_should_list_the_archived_tasks_by_cost`: `run_archived(sort: cost, limit 2)` → most expensive first, `more: factory list --archived --sort cost --offset 2`.
- `it_should_fail_to_sort_a_list_that_is_not_archived_as_a_usage_error`: `list --sort cost` exits 2.

Server (`crates/factory-server/src/http/tests.rs`):
- `it_should_answer_the_archive_of_a_project` (updated): rows with `cost_usd`, `agent_seconds`.
- `it_should_pass_the_sort_to_the_archive`: `?sort=longest` → most agent time first.
- `it_should_answer_the_archive_stats_of_a_project`: `GET /projects/-/archive/stats` → 200 `ArchiveStatsView`.

Desktop API (`apps/desktop/src/api/http-factory.test.ts`):
- `it("should read the archive sorted")`: `sort=cost` in the query.
- `it("should read the archive stats of a project")`: `GET …/projects/todo-cli/archive/stats` → the stats.

Fake factory (`apps/desktop/src/api/fake-factory.test.ts`):
- `it("should list the fake archive newest first with counts")` (updated): rows carry `cost_usd`, `agent_seconds` from their sessions.
- `it("should sort the fake archive by cost and agent time")`.
- `it("should answer the fake archive stats")`: window, merged count, spent, medians, by phase with revise in review.

Archive frame (`apps/desktop/src/archive/ArchiveScreen.test.tsx`, as every Archive test below):
- `it("should show the archive header like the board's")`: "‹ Board", heading "Archive", "tasks closed or cancelled before today", project menu, "Archive", "Settings", "New task"; picking another project reads its archive.

Archive rows:
- `it("should list each archived task with what it took and cost")` (replaces "grouped by week and month"): column headers; row "#12 Pin todos", "✓ Merged", "PR #41 ↗", "3 h 10 m", "$31.20", "Thu 3 Dec"; a cancelled row "—", "—", "$0.00".

Archive groups:
- `it("should head each group with its count and cost")`: "This week · 1 task · $31", "Last week · 2 tasks · $25", "October 2025 · 1 task · $1".

Archive sort:
- `it("should sort the archive by cost and by agent time")` (replaces "offer only newest first"): options; "Most expensive" asks `sort=cost` offset 0, flat rows, no group header; "Longest" asks `sort=longest`; "Newest first" brings groups back.
- `it("should load older tasks")` (updated): next page keeps the sort.

Last 30 days:
- `it("should show the last 30 days")`: "34 tasks merged", "$897 spent", "2 h 40 m median agent time", "$26 median per task".
- `it("should show no medians if no task ended in 30 days")`: "—" tiles, "Nothing spent in the last 30 days.".
- `it("should say the last 30 days could not be read")`: stats refused, rows still listed.

Where the money went:
- `it("should show where the money went by phase")`: legend "Planning 24%", "Building 52%", "Verification 16%", "Publishing 8%", no Review; one bar part per phase.

### 3. Below the entry point

- `it_should_parse_every_archive_sort`, `it_should_fail_if_archive_sort_is_unknown` (`domain/task/archive_sort.rs`): supports "Cost, time and sort".
- `it_should_add_a_session_to_its_phase`, `it_should_count_revise_as_review`, `it_should_add_nothing_for_a_phase_without_agents`, `it_should_sum_every_session_of_a_timeline` (`domain/task/task_usage.rs`): supports "Usage recorded at session end" and "Backfill".
- `it_should_keep_tasks_ended_in_the_last_30_days_only` (`domain/task/archive_stats.rs`): the window boundary (ended exactly at today − 29 days counts, a second before does not); supports "Archive stats".
- `it_should_say_agent_time_in_hours_and_minutes` (`views/archive_view.rs`, `took_text`): "-", "<1 m", "40 m", "3 h 10 m", "4 h 05 m"; supports CLI.
- `it("should say agent time in hours and minutes")`, `it("should say a cost in whole dollars")` (`apps/desktop/src/archive/archive-text.test.ts`): supports "Archive rows" and "Last 30 days".
- `it("should share the cost by phase in whole percents")`, `it("should leave out phases with no cost")`, `it("should share nothing when nothing was spent")` (`apps/desktop/src/archive/cost-shares.test.ts`): supports "Where the money went".
- `it("should total the cost of each group")`, `it("should name a month of this year without its year")`, `it("should date a row of this week or last with its weekday")` (`apps/desktop/src/archive/archive-groups.test.ts`): supports "Archive groups" and "Archive rows".

### 4. End to end

- `an archived task shows what its agents spent and took` (`e2e-tests/tests/archive.spec.js`): add a task, `plan` it by CLI, wait for `ready-to-build` (one planning session, $1.50), cancel it, `backdate` 2 days, reload, open "Archive": its row shows "$1.50" and a Took; group header "· 1 task · $2"; aside "$2 spent" and legend "Planning 100%"; "Most expensive" lists it first with no group header.
- `an archived task leaves the board and opens read-only from the archive` (updated): rows are table rows (`getByRole('row')`) and the outcome reads "✕ Cancelled".
