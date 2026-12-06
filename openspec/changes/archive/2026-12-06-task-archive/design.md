## Review

- Archived is computed on every read (closed or cancelled before the server's local midnight, from the latest history entry entering `closed`/`cancelled`), not a stored flag or event: e.g. a task cancelled yesterday is gone from `factory list` and `GET /tasks` today, and `factory list --archived` prints `2026-12-05  cancelled -        remote-sync`.
- "Today" is the server's local day through a new `Clock::start_of_today` (`chrono::Local`), not a client-sent offset nor a rolling 24 h; the desktop keeps its own local-day check for Done today, which agrees when server and app share a machine.
- Outcome from the closing history entry: `pull request closed` → `closed`, other closes → `merged`, cancelled → `cancelled`, not from `pull_request_status` (absent on tasks stored before it); chips are All / Merged / Cancelled, a `closed` task only counts in All.
- Search, outcome filter, counts and paging run on the server (`offset` + `limit`, default 50, max 200), not in the app over loaded pages, so search and counts cover tasks not loaded yet.
- Read-only = the task view's new `archived`, not "opened from the Archive": an archived task shows no move, "Cancel task", "Remove record" or route switch, while a task closed today keeps "Remove record"; "Copy into a new task" is on every cancelled task and reads its images through `attachment`.
- No worktree cleanup on archiving: close, merge, merged-outside, PR-closed and cancel all remove the worktree before the move (or refuse / block when work would be lost); none of the existing projects has a leftover.
- New types: `Ending`, `ArchivePage`, `Archive`, `ArchiveCounts`, `ArchiveFinder`, `Clock::start_of_today`, `Task::{ended_at, ending, is_archived}`, `TaskSummary.archived`, `Query::Archive`, `Reply::Archive`, `ArchiveView`, `ArchivedTaskView`, `ArchiveCountsView`, `TaskView.archived`; TS `ArchivedTask`, `Archive`, `ArchiveQuery`, `Factory.archive`, `Task.archived`, `ArchiveScreen`, `useArchive`, `archiveGroups`, `outcomeText`, `copyOfTask`, routes `archive` and `task.from`.
- API: new `GET /projects/{p}/archive`, `archived` in task views, lists without archived tasks; CLI `list --archived [--offset] [--limit]`; stored files: none. Out of scope: costs, durations, their sorts and stats (`archive-cost-stats`), live refresh of the Archive screen (read on open, search, chip and page).
- Assumed: weeks start Monday; group counts are the rows listed, not the group's total; CLI dates are UTC; an archived task needs no "Next waiting".
- Risks: tasks finished just before midnight vanish from an open board only at its next reload; offset paging can skip or repeat a row if a task is archived between two pages (at midnight).
- Decided in verification: `ListAll` takes each project's clock from `wiring.ports(&paths).clock`, not a `Wiring.clock` field, which does not exist.
- Decided in verification: `RouteSection`'s `readOnly` is optional (default false), not required, so its other uses need not pass it.
- Decided in verification: rows date with `closedDate` and head with `archivedHeading` from `archive-groups.ts`, not a `shortDate` helper.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Archive types
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  class Task {
    +ended_at() Option~DateTime~
    +ending() Option~Ending~
    +is_archived(today) bool
  }
  class Ending {
    Merged
    PullRequestClosed
    Cancelled
  }
  class ArchivePage {
    search
    ending
    offset
    limit
  }
  class Archive {
    +tasks: Vec~Task~
    +counts: ArchiveCounts
    +more: bool
    +of(tasks, today, page) Archive
  }
  class ArchiveCounts
  class ArchiveFinder {
    +find(page) Archive
  }
  class Clock {
    +start_of_today() DateTime
  }
  class TaskLister {
    +list() drops archived
  }
  class ArchiveView
  Task --> Ending
  Archive --> ArchiveCounts
  Archive ..> ArchivePage
  ArchiveFinder --> Archive
  ArchiveFinder --> Clock
  TaskLister --> Clock
  ArchiveView ..> Archive
  class Task:::changed
  class Ending:::new
  class ArchivePage:::new
  class Archive:::new
  class ArchiveCounts:::new
  class ArchiveFinder:::new
  class Clock:::changed
  class TaskLister:::changed
  class ArchiveView:::new
```

## Types & Signatures

```rust
// crates/factory-core/src/infrastructure/shared/clock.rs
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
    /// The first moment of the current day: local midnight for the system
    /// clock, UTC midnight of `now` for the test clocks.
    fn start_of_today(&self) -> DateTime<Utc>;
}
```

```rust
// crates/factory-core/src/domain/task/ending.rs
/// How a closed or cancelled task ended. Wire names: merged, closed, cancelled.
pub enum Ending {
    Merged,
    PullRequestClosed,
    Cancelled,
}

impl Ending {
    pub const ALL: [Ending; 3];
    /// "unknown outcome '<value>'; expected one of: merged, closed, cancelled".
    pub fn parse(value: &str) -> Result<Self, ValidationError>;
    pub fn as_str(self) -> &'static str;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The time of the latest history entry moving it into closed or
    /// cancelled; None unless the task is in one of them.
    pub fn ended_at(&self) -> Option<DateTime<Utc>>;
    /// Cancelled; PullRequestClosed when the closing entry is
    /// `pull request closed`; Merged for any other close. None if not ended.
    pub fn ending(&self) -> Option<Ending>;
    /// Ended before `start_of_today`.
    pub fn is_archived(&self, start_of_today: DateTime<Utc>) -> bool;
}
```

```rust
// crates/factory-core/src/domain/task/task_summary.rs
pub struct TaskSummary {
    // … existing fields …
    /// Closed or cancelled before today.
    pub archived: bool,
}
```

```rust
// crates/factory-core/src/domain/task/archive_page.rs
pub const DEFAULT_ARCHIVE_LIMIT: usize = 50;
pub const MAX_ARCHIVE_LIMIT: usize = 200;

/// Which archived tasks to answer.
pub struct ArchivePage {
    search: Option<String>,
    ending: Option<Ending>,
    offset: usize,
    limit: usize,
}

impl ArchivePage {
    /// Search trimmed and lowercased, blank = none; "limit must be between
    /// 1 and 200, not <n>"; an unknown outcome fails as `Ending::parse`.
    pub fn new(
        search: Option<&str>,
        outcome: Option<&str>,
        offset: Option<u32>,
        limit: Option<u32>,
    ) -> Result<Self, ValidationError>;
    pub fn search(&self) -> Option<&str>;
    pub fn ending(&self) -> Option<Ending>;
    pub fn offset(&self) -> usize;
    pub fn limit(&self) -> usize;
}
```

```rust
// crates/factory-core/src/domain/task/archive.rs
pub struct ArchiveCounts {
    pub all: usize,
    pub merged: usize,
    pub closed: usize,
    pub cancelled: usize,
}

/// A page of the archived tasks.
pub struct Archive {
    pub tasks: Vec<Task>,
    /// Over the tasks matching the search, whatever the ending and page.
    pub counts: ArchiveCounts,
    pub more: bool,
}

impl Archive {
    /// Archived tasks matching the search, counted; then the ending kept,
    /// newest `ended_at` first then slug, `offset` skipped, `limit` taken.
    pub fn of(tasks: Vec<Task>, start_of_today: DateTime<Utc>, page: &ArchivePage) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/mod.rs
pub mod archive;
pub mod archive_page;
pub mod ending;
```

```rust
// crates/factory-core/src/domain/services/archive_finder.rs
pub struct ArchiveFinder {
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl ArchiveFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self;
}

pub trait ArchiveFinderApi: Send + Sync {
    /// The page of the archive asked for, as of the clock's today.
    fn find(&self, page: &ArchivePage) -> Result<Archive, TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_lister.rs
impl TaskLister {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        plans: Arc<dyn PlanRepository>,
        locks: TaskLocks,
        clock: Arc<dyn Clock>,
    ) -> Self;
}

pub trait TaskListerApi: Send + Sync {
    /// Every task that is not archived, oldest first.
    fn list(&self) -> Result<Vec<TaskSummary>, TaskError>;
    // … list_waiting_on_human, find, summarise unchanged; summarise fills `archived` …
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields …
    pub archive: ArchiveFinder,
}

pub fn task_lister(paths: FactoryPaths, clock: Arc<dyn Clock>) -> TaskLister;
```

```rust
// crates/factory-core/src/api/query.rs
pub enum Query {
    // … existing variants …
    /// The project's archived tasks, newest closed first, a page at a time.
    Archive {
        search: Option<String>,
        outcome: Option<String>,
        offset: Option<u32>,
        limit: Option<u32>,
    },
}
```

```rust
// crates/factory-core/src/api/queries.rs
fn archive(
    services: &Services,
    search: Option<String>,
    outcome: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<ArchiveView, ApiError>;
```

```rust
// crates/factory-core/src/api/reply.rs
pub enum Reply {
    // … existing variants …
    Archive(ArchiveView),
}
// views! { …, Archive(ArchiveView) }
```

```rust
// crates/factory-core/src/views/archive_view.rs
pub struct ArchiveView {
    pub tasks: Vec<ArchivedTaskView>,
    pub counts: ArchiveCountsView,
    pub more: bool,
    /// The offset asked for, to say the next one in the text. Not sent.
    #[serde(skip)]
    pub offset: usize,
}

pub struct ArchivedTaskView {
    pub slug: String,
    pub number: Option<u32>,
    pub title: Option<String>,
    pub description: String,
    /// merged, closed or cancelled.
    pub outcome: String,
    pub pull_request_url: Option<String>,
    /// RFC 3339.
    pub closed_at: String,
}

pub struct ArchiveCountsView {
    pub all: usize,
    pub merged: usize,
    pub closed: usize,
    pub cancelled: usize,
}

impl ArchiveView {
    pub fn new(archive: Archive, offset: usize) -> Self;
}

/// `<YYYY-MM-DD>  <outcome:9> <PR #n or -:8> <slug>[  <title>]` per task,
/// then `more: factory list --archived --offset <n>`; or `no archived tasks`.
impl fmt::Display for ArchiveView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields …
    /// Closed or cancelled before today.
    #[serde(default)]
    pub archived: bool,
}
// From<TaskSummary>: archived from the summary; From<Task>: false
```

```rust
// crates/factory-server/src/http/dto.rs
pub struct RequestQuery {
    // … existing fields …
    /// `GET …/archive`: only tasks whose title or description holds it.
    #[serde(default)]
    pub search: Option<String>,
    /// `GET …/archive`: merged, closed or cancelled.
    #[serde(default)]
    pub outcome: Option<String>,
    /// `GET …/archive`: how many tasks to skip.
    #[serde(default)]
    pub offset: Option<u32>,
}
```

```rust
// crates/factory-server/src/http/projects.rs
/// `GET /projects/{p}/archive`.
pub async fn archive(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError>;
// http/mod.rs: .route("/projects/{project}/archive", get(projects::archive))
```

```rust
// crates/factory-cli/src/cli/list.rs
/// The project's archived tasks, a page at a time.
pub fn run_archived(client: &Client, offset: Option<u32>, limit: Option<u32>) -> Result<ArchiveView, CliError>;
// cli/mod.rs: List { waiting, all, #[arg(long, conflicts_with_all = ["waiting", "all"])] archived,
//   #[arg(long, requires = "archived")] offset: Option<u32>, #[arg(long, requires = "archived")] limit: Option<u32> }
```

```ts
// apps/desktop/src/api/factory.ts
export type ArchiveOutcome = "merged" | "closed" | "cancelled";

export interface ArchivedTask {
  slug: string;
  number: number | null;
  title: string | null;
  description: string;
  outcome: ArchiveOutcome;
  pull_request_url: string | null;
  closed_at: string;
}

export interface Archive {
  tasks: ArchivedTask[];
  counts: { all: number; merged: number; closed: number; cancelled: number };
  more: boolean;
}

export interface ArchiveQuery {
  search?: string;
  outcome?: ArchiveOutcome;
  offset?: number;
  limit?: number;
}

export interface Task {
  // … existing fields …
  /** Closed or cancelled before today; absent from older servers. */
  archived?: boolean;
}

export interface Factory {
  // … existing methods …
  /** The project's archived tasks, newest closed first, a page at a time. */
  archive(project: string, query?: ArchiveQuery): Promise<Archive>;
}
```

```ts
// apps/desktop/src/api/fake-task.ts
/** Closed or cancelled before the local day of `now` began. */
export function isArchived(fake: FakeTask, now: Date): boolean;
/** The archived list of `tasks` as the factory answers it. */
export function archiveOf(tasks: readonly FakeTask[], query: ArchiveQuery, now: Date): Archive;
```

```ts
// apps/desktop/src/app/app-context.ts
export type Route = { name: "board" } | { name: "archive" } | { name: "task"; slug: string; from?: "archive" };

export type DialogRequest =
  | { name: "new-task"; copy?: { description: string; images: File[] } }
  // … other dialogs unchanged …
```

```ts
// apps/desktop/src/app/useArchive.ts
export const ARCHIVE_PAGE = 50;

export interface ArchiveList {
  readonly loaded: Loaded<Archive>;
  readonly loadingMore: boolean;
  loadMore(): void;
}

/** Reads the first page whenever `search` or `outcome` change; `loadMore` adds the next. */
export function useArchive(project: string, search: string, outcome: ArchiveOutcome | undefined): ArchiveList;
```

```ts
// apps/desktop/src/archive/archive-groups.ts
export interface ArchiveGroup {
  readonly heading: string;
  readonly tasks: readonly ArchivedTask[];
}

/** "This week" (since Monday), "Last week", then "<Month> <year>", by local `closed_at`, newest first, empty ones left out. */
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[];
/** "merged" | "cancelled" | "PR closed". */
export function outcomeText(outcome: ArchiveOutcome): string;
/** "#12 Pin todos": the number, then the title, or the request while there is no title. */
export function archivedHeading(task: ArchivedTask): string;
/** "28 Nov" for a day this year, "4 Nov 2025" before. */
export function closedDate(closedAt: string, now: Date): string;
```

```tsx
// apps/desktop/src/archive/ArchiveScreen.tsx
/** The project's archived tasks: search, chips, sort, groups, "Load older tasks" and the "How it works" note. */
export function ArchiveScreen(): JSX.Element;
```

```ts
// apps/desktop/src/app/moves.ts
/** The description and the images of a task that could be read, and whether any could not. */
export async function copyOfTask(project: string, detail: TaskDetail): Promise<{ description: string; images: File[]; missed: boolean }>;
```

```tsx
// apps/desktop/src/dialogs/NewTaskDialog.tsx
export function NewTaskDialog({ copy, onClose }: { copy?: { description: string; images: File[] }; onClose(): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/RouteSection.tsx
export function RouteSection({ task, onSetRoute, busy, readOnly }: { task: Task; onSetRoute(kind: Route["kind"]): void; busy: boolean; readOnly?: boolean }): JSX.Element | null;
```

```tsx
// apps/desktop/src/task/TaskScreen.tsx
interface Props {
  slug: string;
  project: ProjectBoard;
  /** Where the back button goes: the board, or the Archive. */
  from?: "archive";
}
```

```js
// e2e-tests/helpers/factory.js
/** Moves the task's end (and every history entry and `updated_at` after `days` ago) `days` days back in its record. */
backdate(slug, days)
```

## Call Stack

Archived list:
- `GET /api/v1/projects/{p}/archive?search&outcome&offset&limit` → `projects::archive(factory, project, query)` → `run_blocking` → `Factory::query(&selector, Query::Archive { search, outcome, offset, limit })` → `queries::archive(services, …)`
  - `ArchivePage::new(search.as_deref(), outcome.as_deref(), offset, limit)?` (→ 400 `invalid-input`)
  - `services.archive.find(&page)` → `tasks.list()` → `Archive::of(tasks, clock.start_of_today(), &page)` → `task.is_archived(today)`, `task.ending()`, `task.ended_at()`
  - `ArchiveView::new(archive, page.offset())`
- `factory list --archived [--offset] [--limit]` → `list::run_archived(client, offset, limit)` → `client.query(Query::Archive { search: None, outcome: None, offset, limit })` → same → `ArchiveView` printed by `Display` or as JSON.

Lists without archived tasks:
- `factory list` / `GET /projects/{p}/tasks` → `queries::list(&services.lister, waiting)` → `TaskLister::list` → `summarise_all(finder.list()?)` then keep `!summary.archived`.
- `factory list --all` / `GET /tasks` → `Api::query(ListAll)` → `queries::list_all(…, |project| wiring::task_lister(paths, self.wiring.ports(&paths).clock), …)` → same.
- `TaskLister::summarise(task)` → `archived: task.is_archived(clock.start_of_today())` → `TaskView.archived` (status, lists, command replies).

Archive screen:
- `TopBar` "Archive" → `app.go({ name: "archive" })` → `App` renders `<ArchiveScreen />` → `useArchive(app.project, search, outcome)` → `factory.archive(project, { search, outcome, offset: 0, limit: ARCHIVE_PAGE })`; `loadMore` → `{ …, offset: rows listed }`, rows appended → `archiveGroups(tasks, now)` → rows with `outcomeText`, `PullRequestLink`, `closedDate`.
- Row title → `app.go({ name: "task", slug, from: "archive" })` → `<TaskScreen from="archive">` → back button "Archive" → `app.go({ name: "archive" })`.

Read-only and copy:
- `TaskAside(detail)` with `task.archived` → no move boxes, no "Cancel task", no "Remove record", `RouteSection readOnly`, `Description` without edit.
- Cancelled task → "Copy into a new task" → `copyOfTask(project, detail)` → `factory.attachment(project, slug, name)` per attachment → `new File([blob], name, { type: media_type })`, failures skipped → `missed` → `app.notify("Not every image could be copied.")` → `app.show({ name: "new-task", copy: { description, images } })` → `<NewTaskDialog copy={…}>` initial state.

Fake:
- `FakeFactory.board()` → tasks with `!isArchived(fake, now())`; task views carry `archived`; `FakeFactory.archive(project, query)` → `archiveOf(project tasks, query, now())`.

## Test Plan

### 1. Through the entry point

Core tests are in `crates/factory-core/src/api/tests.rs`, clock fixed at 2026-01-01T00:00Z.

Archived list newest first:
- `it_should_list_the_archived_tasks_newest_first`: tasks cancelled 3 days ago and merged 2 days ago, a backlog task and a task closed today → the two archived views, merged first, with outcome, `closed_at`, PR url, number, title, description; counts `{2, 1, 0, 1}`; `more` false.

Outcome closed:
- `it_should_list_a_task_whose_pull_request_was_closed_as_closed`: closing entry `pull request closed` → outcome `closed`, counted in `closed`.

Search:
- `it_should_list_only_the_archived_tasks_that_match_the_search`: " DUE " keeps "Add due dates" (description) and a task titled "Due dates" (title); counts follow the search.

Outcome filter:
- `it_should_list_only_the_archived_tasks_of_an_outcome`: `outcome: cancelled` → one task, counts unchanged.

Paging:
- `it_should_page_the_archived_tasks`: 3 archived, offset 1 limit 1 → second newest, `more` true; offset 2 → oldest, `more` false.

Refusals:
- `it_should_fail_to_list_the_archive_if_limit_is_out_of_range`: limit 0 → `invalid-input` "limit must be between 1 and 200, not 0".
- `it_should_fail_to_list_the_archive_if_outcome_is_unknown`: `lost` → `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled".

Lists without archived tasks:
- `it_should_leave_archived_tasks_out_of_the_list`: tasks cancelled yesterday and closed today → `Query::List` lists only the one closed today, its `archived` false.
- `it_should_show_an_archived_task_with_its_status`: status of a task cancelled last week → `archived` true, phase cancelled.

CLI (`crates/factory-cli/src/cli/list.rs`, then the binary in `crates/factory-cli/tests/exit_codes.rs`):
- `it_should_leave_archived_tasks_out_of_every_project`: `run_all` with a task closed last week and a backlog task → only the backlog task.
- `it_should_list_the_archived_tasks_as_text`: two archived tasks → the two lines of the spec scenario.
- `it_should_say_how_to_read_more_archived_tasks`: 3 archived, limit 2 → two lines then `more: factory list --archived --offset 2`.
- `it_should_say_there_are_no_archived_tasks`: `no archived tasks`.
- `it_should_fail_to_list_archived_with_all_as_a_usage_error`: `list --archived --all` and `list --offset 1` exit 2 with clap's usage error.

Server (`crates/factory-server/src/http/tests.rs`):
- `it_should_answer_the_archive_of_a_project`: `GET /projects/{p}/archive?outcome=cancelled&limit=1` → 200 `ArchiveView`.
- `it_should_fail_archive_if_offset_is_not_a_number`: `offset=next` → 400 "invalid query: …".
- `it_should_leave_archived_tasks_out_of_the_board`: `GET /tasks` without a task cancelled yesterday.

Desktop API (`apps/desktop/src/api/http-factory.test.ts`):
- `it("should read the archive of a project")`: `GET …/projects/todo-cli/archive` with `search`, `outcome`, `offset`, `limit` in the query → the archive.

Fake factory (`apps/desktop/src/api/fake-factory.test.ts`):
- `it("should leave archived fake tasks out of the board")`.
- `it("should list the fake archive newest first with counts")`.
- `it("should search, filter and page the fake archive")`.
- `it("should mark an archived fake task in its view")`.

Board (`apps/desktop/src/board/Board.test.tsx`):
- `it("should open the archive from the top bar")`: "Archive" between the project menu and "Settings"; click → Archive heading; "‹ Board" back.
- `it("should say older tasks are in the archive")`: Done today's hint.

Archive groups and rows (`apps/desktop/src/archive/ArchiveScreen.test.tsx`, as the next five):
- `it("should list archived tasks grouped by week and month")`: groups with counts, rows with "#12 Pin todos", "merged", "PR #41 ↗", date; the "How it works" note.

Archive search:
- `it("should search the archive")`: typing "sync" asks with `search` and offset 0, lists the match; "No archived task matches “zzz”."

Archive chips:
- `it("should filter the archive by outcome")`: "Cancelled 3" pressed asks `outcome=cancelled`; chips keep the counts.

Archive sort:
- `it("should offer only newest first as the sort")`.

Load older tasks:
- `it("should load older tasks")`: `more` → button, asks offset 50, rows appended, button gone.

Open and back:
- `it("should open an archived task and come back to the archive")`: row → task screen with "Archive" back button → Archive.

Empty and failed:
- `it("should say the archive is empty")`.
- `it("should say the archive could not be read")`.

Read-only (`apps/desktop/src/task/TaskAside.test.tsx`, as the next one):
- `it("should show an archived task without any move")`: archived closed task with a route → no route switch, no "Remove record", no "Cancel task"; PR link shown.
- `it("should still offer remove record on a task closed today")`.

Copy a cancelled task:
- `it("should copy a cancelled task into a new task")`: click → New task dialog with the description and `sketch.png`; "Add to backlog" sends the add and the attachment.
- `it("should copy a cancelled task without the images it cannot read")`: an attachment refused → notice, other images picked.
- `it("should not offer copy on a task that is not cancelled")`.

### 3. Below the entry point

- `it_should_parse_every_ending` and `it_should_fail_if_ending_is_unknown` (`domain/task/ending.rs`).
- `it_should_take_an_archive_page_with_a_limit_from_1_to_200`, `it_should_reject_an_archive_limit_outside_1_to_200`, `it_should_ignore_a_blank_search` (`domain/task/archive_page.rs`): supports "Archived list".
- `it_should_end_at_the_latest_move_into_closed_or_cancelled`, `it_should_not_end_a_task_in_flight`, `it_should_archive_a_task_ended_before_today_only` (`domain/task/task.rs`): the midnight boundary (ended exactly at the start of today is not archived); supports "Lists without archived tasks".
- `it_should_start_today_at_midnight_of_the_fixed_time` (`infrastructure/shared/clock.rs`).
- `it("should group by this week, last week and month")`, `it("should start the week on monday")`, `it("should name a month of another year with its year")` (`apps/desktop/src/archive/archive-groups.test.ts`): supports "Archive screen".

### 4. End to end

- `an archived task leaves the board and opens read-only from the archive` (`e2e-tests/tests/archive.spec.js`): add and cancel a backlog task by CLI, `backdate` it 8 days, reload: not on the board; "Archive" → its row under a group with "cancelled"; open it: no "Remove record"; "Copy into a new task" → dialog with its description; "Add to backlog" → new task on the board's Not started.
