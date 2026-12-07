## Review

- The task screen becomes a state card on top (by `needOf`), a 220 px document list with the selected document beside it, and a 340 px fact side: e.g. opening a task blocked on Q7 in publishing shows an amber "Needs you · publishing is paused" card with Q7's options and "Send answer, resume publishing", Your request selected below, and the side's "● waiting on you · 18 m", Phases with times, Cost, Activity and Actions.
- Decided (Q1 = b): removing an image of a backlog task is a new `DELETE …/attachments/{name}` (`TaskDetacher`, `Command::Detach`), not left out; no CLI verb, as attaching has none either (only `http_transport` maps the command).
- Decided (Q2 = a): the backlog request saves itself 2 s after typing stops and at once on "Read", leaving the screen or "Start planning" (which waits for the save), not only on leaving.
- Document rules mirror the old tab rules: Proposal opens when the plan waits for approval, Your request otherwise; kept across reads; re-chosen only when the need changes to a human one other than agent-idle; an empty document is hidden, not greyed (Checks reads "not run yet" once there is a worktree).
- Forms move as they are (questions, findings, plan gap, checks + answer, verdict, approve, close-if-merged) into the Needs you card; agent-idle, not-ready, review, merging, queued, paused, limited and nothing get a neutral card with today's sentences, not amber.
- New public types: TS `Factory.detach`, `TaskDocument`, `DocumentRow`, `PhaseTime`, `ChecklistGroup`, `PullRequestFacts`, `Autosave`; Rust `TaskDetacher`/`TaskDetacherApi`, `AttachmentRepository::delete`, `Task::ensure_detachable`, `Command::Detach`, `Services.detacher`.
- API: new `DELETE /api/v1/projects/{p}/tasks/{t}/attachments/{name}` (200 with the removed attachment, 409 `illegal-move` outside the backlog, 404 `attachment-not-found`); stored files: none.
- Out of scope: "Stop agent" (no call stops only the agent), renaming the title, Screenshots, draft tasks, "You added <image>" history lines (attaching records none), a per-file Changes list (only counts exist).
- Assumed: several open questions stack in one card with one send ("questions 7–9"); "All activity ▸" opens an Activity document under Agents; the live tail shows the board's 5 lines, not 6; "Saved" is grey, not green (green is only for a live agent); the backlog has no document list; route and "Copy into a new task" sit in Actions; Specs holds every plan file but proposal, design and tasks; the Needs you card's "asked … ago" is the task's `updated_at` (questions carry no time).
- Risks: a large rewrite of `TaskScreen.test.tsx`, `TaskAside.test.tsx` and 8 e2e specs; autosave edits re-run the title agent once per save (accepted with Q2).
- Decided while building: `asideStatus` also takes `readiness` and `queued` (not just `task, need, created, now`), as the muted status sentence is `statusOf`'s, which needs both.
- Decided while building: the fake's task detail carries `plan_progress` like the factory's, so the running card shows progress on the fake board.
- Decided while building: in the backlog, "All activity ▸" and "Detail ▸" replace the request with that document, as the specs say both select it and there is no list; leaving and reopening the task shows the request again.
- Decided while building: the sample board gains `archive-by-month` (publishing, one open question, cost, changed files), as no seeded question task showed "Send answer", Cost or "<n> files"; "<n> answered" was checked on it after sending the answer, since one list cannot show it beside "<k> open · <n>".
- Decided in verification: the `asideStatus` signature and call in ## Types & Signatures and ## Call Stack now carry `readiness` and `queued`, as the code does (not the four-argument form).
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Task screen pieces
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  class TaskScreen
  class StateCard
  class NeedsYouCard
  class AgentRunningCard
  class NotStartedCard
  class StandingCard
  class DocumentList
  class TaskDocumentView
  class RequestDocument
  class TaskAside
  class task_documents["task-documents.ts"]
  class useAutosave
  class TaskTabs
  TaskScreen --> StateCard
  TaskScreen --> DocumentList
  TaskScreen --> TaskDocumentView
  TaskScreen --> TaskAside
  TaskScreen --> useAutosave
  StateCard --> NeedsYouCard
  StateCard --> AgentRunningCard
  StateCard --> NotStartedCard
  StateCard --> StandingCard
  TaskDocumentView --> RequestDocument
  DocumentList ..> task_documents
  class TaskScreen:::changed
  class StateCard:::new
  class NeedsYouCard:::new
  class AgentRunningCard:::new
  class NotStartedCard:::new
  class StandingCard:::new
  class DocumentList:::new
  class TaskDocumentView:::new
  class RequestDocument:::new
  class TaskAside:::changed
  class task_documents:::new
  class useAutosave:::new
  class TaskTabs:::removed
```

```mermaid
---
title: Removing an image
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
  class Command {
    Detach(task, name)
  }
  class TaskDetacher {
    +detach(slug, name) Attachment
  }
  class Task {
    +ensure_detachable()
  }
  class AttachmentRepository {
    +delete(slug, name)
  }
  class HttpTasks["http/tasks.rs detach"]
  HttpTasks --> Command
  Command --> TaskDetacher
  TaskDetacher --> Task
  TaskDetacher --> AttachmentRepository
  class Command:::changed
  class TaskDetacher:::new
  class Task:::changed
  class AttachmentRepository:::changed
  class HttpTasks:::new
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// Ok in the backlog; else `IllegalMove { action: "remove images from", phase }`.
    pub fn ensure_detachable(&self) -> Result<(), TaskError>;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_attachment_repository.rs
pub trait AttachmentRepository: Send + Sync {
    // … list, insert, content unchanged …
    /// Deletes the image's file.
    fn delete(&self, slug: &TaskSlug, name: &AttachmentName) -> anyhow::Result<()>;
}
```

```rust
// crates/factory-core/src/domain/services/task_detacher.rs
pub struct TaskDetacher {
    tasks: Arc<dyn TaskRepository>,
    attachments: Arc<dyn AttachmentRepository>,
}

impl TaskDetacher {
    pub fn new(tasks: Arc<dyn TaskRepository>, attachments: Arc<dyn AttachmentRepository>) -> Self;
}

pub trait TaskDetacherApi: Send + Sync {
    /// Removes an image the backlog task lists and answers it as it was:
    /// `NotFound`, `IllegalMove`, or `AttachmentNotFound` for a name it does
    /// not list. The caller holds the task's lock.
    fn detach(&self, slug: &TaskSlug, name: &str) -> Result<Attachment, TaskError>;
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Services {
    // … existing fields …
    pub detacher: TaskDetacher,
}
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing variants …
    /// Remove an image of a backlog task, by its name.
    Detach { task: String, name: String },
}
// Command::task(): Self::Detach { task, .. } => Some(task)
```

```rust
// crates/factory-core/src/api/commands.rs
/// Answers `Reply::Attachment` with the removed image's view.
fn detach(services: &Services, slug: &TaskSlug, name: String) -> Result<AttachmentView, ApiError>;
```

```rust
// crates/factory-server/src/http/tasks.rs
/// `DELETE …/attachments/{name}`.
pub async fn detach(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
) -> Answer;
// http/mod.rs: .route("{task}/attachments/{name}", get(tasks::attachment).delete(tasks::detach))
// crates/factory-cli/src/cli/http_transport.rs: Command::Detach → DELETE …/attachments/{name}, reads AttachmentView
```

```ts
// apps/desktop/src/api/factory.ts
export interface Factory {
  // … existing methods …
  /** Removes an image of a backlog task. */
  detach(project: string, slug: string, name: string): Promise<void>;
}
```

```ts
// apps/desktop/src/api/fake-task.ts
/** Without the image `name`; refuses outside the backlog and for a name the task does not list. */
export function detach(fake: FakeTask, name: string): FakeTask;
```

```ts
// apps/desktop/src/task/task-documents.ts
export type TaskDocument =
  | "request" | "proposal" | "design" | "specs" | "tasks"
  | "questions" | "findings" | "checks" | "changes" | "pull-request"
  | "usage" | "sessions" | "activity";

export type DocumentGroup = "Request" | "Plan" | "Decisions" | "Proof" | "Usage" | "Agents";

export type GateRound = Extract<TimelineEntry, { kind: "gate" }>;

/** One row of the list "Documents": its label, its count or state, and the count's tone. */
export interface DocumentRow {
  readonly id: TaskDocument;
  readonly group: DocumentGroup;
  readonly label: string;
  readonly count: string | undefined;
  readonly tone: "human" | "running" | "failure" | "muted" | undefined;
}

/** The documents the task has, in list order, each with its count; `gates` are the timeline's gate rounds, undefined while unread. */
export function documentsOf(detail: TaskDetail, activity: readonly ActivityItem[], gates: readonly GateRound[] | undefined): DocumentRow[];
/** Proposal (else the first plan document) when the need is "plan" and the task has one; "request" otherwise. */
export function openingDocument(need: Need, rows: readonly DocumentRow[]): TaskDocument;
/** As `tabAfterUpdate` did: the opening document when the need changed to a human one other than agent-idle; "request" when `selected` is gone; `selected` otherwise. */
export function documentAfterUpdate(selected: TaskDocument, before: Need, after: Need, rows: readonly DocumentRow[]): TaskDocument;
/** Plan files but proposal.md, design.md and tasks.md, in path order. */
export function specFiles(files: readonly PlanFile[], folder: string | null): PlanFile[];
```

```ts
// apps/desktop/src/task/task-checklist.ts
export interface ChecklistGroup {
  /** The level 2 heading above the items; undefined for items before any. */
  readonly heading: string | undefined;
  readonly items: readonly { text: string; done: boolean }[];
}
/** The checkbox lines of tasks.md grouped under their "## " headings, empty groups left out. */
export function taskChecklist(markdown: string): ChecklistGroup[];
```

```ts
// apps/desktop/src/task/phase-times.ts
export interface PhaseTime {
  readonly phase: Phase;
  /** Summed over each stay; undefined for a phase not reached. */
  readonly seconds: number | undefined;
  readonly state: "done" | "current" | "upcoming";
}
/** The list "Phases": the six pipeline phases, review/revise/merging once entered, closed or cancelled when current. */
export function phaseTimes(history: readonly HistoryEntry[], current: Phase, now: Date): PhaseTime[];
/** "1 d", "26 m", "1 h 12 m", "2 d 3 h", "<1 m". */
export function phaseDuration(seconds: number): string;
```

```ts
// apps/desktop/src/task/state-card-text.ts
/** "Needs you · publishing is paused", "… · the plan waits for your verdict", "… · the pull request waits for your approval". */
export function needsYouHeading(task: Task, need: Need): string;
/** "asked 18 m ago · question 7" or "asked 18 m ago · questions 7–9". */
export function askedLine(task: Task, open: readonly Question[], now: Date): string;
/** "Building agent running", then "· <elapsed>" and "· <progress>" when known. */
export function runningLine(task: Task, now: Date): string;
/** The "You'll be asked …" sentence by phase, with " So far: <n> finding(s)." in verification. */
export function askedWhen(task: Task, findings: readonly Finding[]): string;
/** The side's status under the title, and its tone. */
export function asideStatus(task: Task, need: Need, created: string | undefined, now: Date, readiness?: Readiness, queued?: QueueEntry | null): { text: string; tone: "human" | "running" | "muted" };
```

```ts
// apps/desktop/src/task/pull-request-facts.ts
export interface PullRequestFacts {
  readonly number: string | undefined;
  /** "Open" | "Merged" | "Closed"; undefined without a status. */
  readonly state: string | undefined;
  /** "✓ tests", "✕ ci green", "○ lint". */
  readonly checks: readonly string[];
  readonly review: string | undefined;
  /** "branch up to date" | "branch behind its base" | undefined. */
  readonly branch: string | undefined;
}
/** Undefined without a pull request. */
export function pullRequestFacts(task: Task): PullRequestFacts | undefined;
```

```ts
// apps/desktop/src/app/useAutosave.ts
export const AUTOSAVE_AFTER_MS = 2_000;
export interface Autosave {
  readonly text: string;
  readonly state: "saved" | "saving" | "unsaved";
  type(text: string): void;
  /** Saves now if the text differs from `saved` and is not blank; resolves whether nothing is left unsaved. */
  flush(): Promise<boolean>;
}
/** Text being edited, saved through `save` `AUTOSAVE_AFTER_MS` after the last `type` and on unmount. */
export function useAutosave(saved: string, save: (text: string) => Promise<boolean>): Autosave;
```

```tsx
// apps/desktop/src/task/StateCard.tsx  (NeedsYouCard.tsx, AgentRunningCard.tsx, NotStartedCard.tsx, StandingCard.tsx beside it)
export function StateCard(props: {
  detail: TaskDetail;
  readiness: Readiness;
  queued: QueueEntry | null;
  need: Need;
  request: Autosave | undefined;
  onShowDocument(document: TaskDocument): void;
  onDone(): void;
}): JSX.Element;
```

```tsx
// apps/desktop/src/task/DocumentList.tsx
export function DocumentList(props: { rows: readonly DocumentRow[]; selected: TaskDocument; onSelect(document: TaskDocument): void }): JSX.Element;
// apps/desktop/src/task/TaskDocumentView.tsx: the selected document's card
export function TaskDocumentView(props: { document: TaskDocument; detail: TaskDetail; activity: readonly ActivityItem[]; timeline: Loaded<TimelineEntry[]>; request: Autosave | undefined; specFile: string | undefined; onChooseSpecFile(path: string): void }): JSX.Element;
// apps/desktop/src/task/RequestDocument.tsx, TasksDocument.tsx, PlanDocument.tsx, ChecksDocument.tsx, ChangesDocument.tsx, PullRequestDocument.tsx,
// QuestionsDocument.tsx (was QuestionsTab.tsx), SessionsDocument.tsx (was LogsTab.tsx); UsageSection.tsx is the Cost and tokens document
```

```tsx
// apps/desktop/src/task/TaskAside.tsx  (PullRequestCard.tsx, PhasesSection.tsx beside it)
export function TaskAside(props: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry | null;
  activity: readonly ActivityItem[];
  onShowDocument(document: TaskDocument): void;
}): JSX.Element;
```

```ts
// removed: apps/desktop/src/task/TaskTabs.tsx, task-tabs.ts (+ test), PhasePath.tsx, phase-path.ts (+ test), PlanViewer.tsx (its file buttons move to PlanDocument)
```

## Call Stack

Remove an image:
- Request document (Edit) "Remove 01-bug.png" → `app.act(() => factory.detach(project, slug, "01-bug.png"))` → `HttpFactory.detach` → `DELETE /api/v1/projects/{p}/tasks/{t}/attachments/01-bug.png` → `tasks::detach(factory, (project, task, name), query)` → `change(factory, project, Command::Detach { task, name })` → `commands::execute` → `on_task(services, task, |slug| detach(services, slug, name))`
  - `services.detacher.detach(slug, &name)` → `tasks.find(slug)?` (→ `NotFound`) → `task.ensure_detachable()?` (→ `IllegalMove`) → `attachments.list(slug)?` find by name (→ `AttachmentNotFound`) → `attachments.delete(slug, &attachment.name)?`
  - `AttachmentView::new(attachment, &services.paths.attachments_dir(slug))` → `Reply::Attachment` → `changed` event → board and task re-read.
- Fake: `FakeFactory.detach` → `change(project, slug, (task) => fakeTask.detach(task, name))`.

Open the task screen:
- `TaskScreen(slug, project, from)` → `useTaskDetail`, `useTimeline`, `useScheduler` → `needOf(task, readiness, queued)`, `activityItems(detail)`, `documentsOf(detail, activity, gateRounds(timeline))` → `selected = openingDocument(need, rows)` on the first read, `documentAfterUpdate(...)` when need or rows change.
- Render: top bar (`waiting`, `nextWaiting`) → `StateCard(need)` → `DocumentList(rows)` + `TaskDocumentView(selected)` (backlog: `RequestDocument` only) → `TaskAside`.

Answer a question:
- `NeedsYouCard` (need questions) → `QuestionsPanel` → "Send answer, resume <phase>" → `sendAnswer(project, slug, answer, images)` → `factory.attach` per image, `factory.answer` → `app.notify(...)`, `onDone()` → board.

Edit the request in the backlog:
- `TaskScreen` → `useAutosave(task.description, (text) => app.act(() => factory.edit(project, slug, text)))` → `RequestDocument` "Edit": `request.type(text)` → timer `AUTOSAVE_AFTER_MS` → `save(text)`; "Read" → `request.flush()`; unmount → `flush()`.
- `NotStartedCard` "Start planning" → `await request.flush()` → when true `app.act(() => startPlanning(project, slug))`.

Follow the agent:
- `AgentRunningCard` → `runningLine(task, now)` → `LogBox` + `LiveTail key={current_log}` → `useLiveTail(project, slug, log)` → `factory.followLog(..., LIVE_TAIL_FROM)`; unmount stops it → `askedWhen(task, findings)`; "Full log" → `app.show({ name: "log", slug, log })`.

Side:
- `TaskAside` → `numberedHeading(task)`, `slugAndBranch` → `PhaseBadge` + `asideStatus(task, need, created, now, readiness, queued)` → `PullRequestCard(pullRequestFacts(task))` → `PhasesSection(phaseTimes(history, phase, now))` → Cost (`phaseUsage(sessions)` total, "Detail ▸" → `onShowDocument("usage")`) → Activity (4 × `shortText`, "All activity ▸" → `onShowDocument("activity")`) → Actions (`Routing`, worktree, copy, cancel / delete / remove).

## Test Plan

### 1. Through the entry point

Core (`crates/factory-core/src/api/tests.rs`):

Remove an image:
- `it_should_detach_an_image_of_a_backlog_task`: backlog task with `01-a.png`, `02-b.jpg`; `Command::Detach` `01-a.png` → `Reply::Attachment` of `01-a.png`; status lists only `02-b.jpg`; record (`updated_at`, history) unchanged.
- `it_should_number_the_next_image_after_a_detach`: after detaching `01-a.png` from `01-a.png`, `02-b.jpg`, attaching `c.png` names it `03-c.png`.
- `it_should_fail_to_detach_if_the_task_is_past_the_backlog`: planning task → `illegal-move` "cannot remove images from a task in planning"; file still there.
- `it_should_fail_to_detach_an_image_the_task_does_not_list`: `../task.json` → `attachment-not-found` "attachment '../task.json' not found for task '<slug>'".
- `it_should_fail_to_detach_if_the_task_is_missing`: `not-found`.

Server (`crates/factory-server/src/http/tests.rs`):
- `it_should_detach_an_image_by_its_name`: `DELETE …/attachments/01-screenshot.png` → 200 attached view, file gone, `changed` event.
- `it_should_fail_to_detach_past_the_backlog`: planning task → 409 `illegal-move`.

CLI (`crates/factory-cli/src/cli/http_transport.rs`):
- `it_should_send_detach_as_a_delete_of_the_attachment`: `Command::Detach` → `DELETE /api/v1/projects/<p>/tasks/<t>/attachments/01-a.png`, reply `Reply::Attachment`.

Desktop API (`apps/desktop/src/api/http-factory.test.ts`, `fake-factory.test.ts`):
- `it("should remove an image of a task")`: `DELETE …/tasks/remote-sync/attachments/01-sketch.png`.
- `it("should remove an image of a fake backlog task")`, `it("should refuse to remove an image of a fake task past the backlog")`.

Task screen frame (`apps/desktop/src/task/TaskScreen.test.tsx`):
- `it("should show the state card, the documents and the side")`: building task → card, list "Documents" with selected document, side heading "#n Title".
- `it("should not say where the task stands in the top bar")`: no title, no status in the top bar.
- `it("should walk through what waits on you")`: "2 of 6 waiting on you", "Next ›" wraps.
- `it("should offer the next task from one that does not wait")`: "Next task ›" opens the first waiting.
- `it("should hide next if no other task waits")`.
- `it("should go back to the archive from an archived task")`: "‹ Archive".

State card by need (`TaskScreen.test.tsx`):
- `it("should show a question in the needs you card")`: header "Needs you · planning is paused", "asked … · question <n>", options as radios with "· recommended", "Agent's full context" collapsed.
- `it("should send the recommended answer and go back to the board")`: request body, notice "Answers sent. An agent resumed planning.".
- `it("should open the earlier answers")`: "<n> earlier answers" selects Questions.
- `it("should add a note and an image to an answer")`: "Add a note or image", image attached before the answer.
- `it("should start fresh when the need changes")`.

Other Needs you forms (`TaskScreen.test.tsx`):
- `it("should decide findings from the needs you card")`.
- `it("should decide a plan gap from the needs you card")`.
- `it("should answer a blocked task from the needs you card")`: checks panel, "Run the checks now", "Answer and resume building".
- `it("should approve the plan from the needs you card")`: "Needs you · the plan waits for your verdict", Proposal selected.
- `it("should approve a pull request from the needs you card")`: "Approving…", "Approved, merging soon".
- `it("should close a task blocked in merging if merged")`.

Agent running card (`TaskScreen.test.tsx`):
- `it("should show the running agent with its live tail")`: "Building agent running · 4 m · plan task 3 of 12", log lines from `writeLog`, "You'll be asked only if the build gets stuck.", no "Stop agent".
- `it("should open the full log")`.
- `it("should stop following the log once the agent ends")`: `following(...) === 0` after the card goes.

Not started card (`TaskScreen.test.tsx`):
- `it("should start planning a backlog task and stay")`.
- `it("should not start planning while the project is not ready")`.

Neutral card (`TaskScreen.test.tsx`):
- `it("should start the agent of an idle task")`, `it("should say the project is not ready")`, `it("should say where a queued task waits")` (with `setScheduler`), `it("should check a task in review now")`, `it("should say where a closed task stands")`, `it("should offer no move on an archived task")`.

Documents (`TaskScreen.test.tsx`):
- `it("should list only the documents a task has with their counts")`: rows and counts of the building seed task.
- `it("should open on the proposal of a plan waiting for approval")`.
- `it("should open on your request otherwise")`.
- `it("should keep the selected document while the task updates")`.
- `it("should select the proposal when the plan is written")`.
- `it("should fall back to your request when the document goes")`.

Request document (`apps/desktop/src/task/RequestDocument.test.tsx`, through `TaskScreen`):
- `it("should render the request with its images")`: markdown heading, "Open 01-sketch.png" → dialog.
- `it("should copy the request")`: clipboard text, "Request copied.".
- `it("should not offer edit past the backlog")`.

Editing the backlog request (`RequestDocument.test.tsx`, fake timers):
- `it("should preview the request as it is typed")`.
- `it("should save the request two seconds after typing stops")`: one `edit` with the new text, "● Saved".
- `it("should save at once when going back to read")`.
- `it("should save before starting planning")`: `edit` then `plan`, in order.
- `it("should not save a blank request")`: "Unsaved changes", no `edit`.
- `it("should keep the text if saving is refused")`: banner, "Unsaved changes".

Backlog images (`RequestDocument.test.tsx`):
- `it("should remove an image of the backlog request")`: `detach` asked, image gone.
- `it("should add images to the backlog request")`.

Plan documents (`apps/desktop/src/task/PlanDocument.test.tsx`, was `PlanViewer.test.tsx`; its markdown, diagram and untrusted tests move here unchanged):
- `it("should render the proposal and design")`, `it("should choose among the spec files and keep the choice")`, `it("should open the shown file in vs code")`.

Tasks document (`TaskScreen.test.tsx`):
- `it("should show the task list grouped with its progress")`.
- `it("should follow ticks while the agent builds")`.

Decisions documents (`TaskScreen.test.tsx`):
- `it("should list every question with its answer")`.
- `it("should show the findings table")`.

Proof documents (`TaskScreen.test.tsx`):
- `it("should list gate rounds in checks and say not run yet")` (`ChecksDocument`).
- `it("should say what the branch changes")`.
- `it("should show the pull request and its comments")`, `it("should open the follow-up task of a comment")`.

Usage and agents documents (`TaskScreen.test.tsx`):
- `it("should show cost and tokens per phase")`: the two-phase scenario; `$7.40+` for a session without usage.
- `it("should list the timeline in sessions and logs")`, and the existing `LogsTab.test.tsx` tests moved to `SessionsDocument.test.tsx` with Logs-tab wording replaced.
- `it("should list the activity by day")`, `it("should show failed attempts in a row as one group")`, `it("should open a session's log without changing the document")`.

Side heading and status (`apps/desktop/src/task/TaskAside.test.tsx`, rewritten):
- `it("should head the side with the number and title")` and `it("should head an untitled task with its description")`; slug and branch.
- `it("should say a task waits on you and for how long")`, `it("should say an agent is running")`, `it("should say a backlog task is not started")`.

Side facts (`TaskAside.test.tsx`):
- `it("should show the pull request card")`: "#48", "Open", "✓ tests", "✕ ci green", "No review yet", "branch up to date", "Open on GitHub ↗"; none without a PR.
- `it("should list the phases with their times")`: current with `aria-current="step"`, upcoming greyed.
- `it("should show the cost and open its detail")`.
- `it("should list the latest four activity entries and open all")`.

Side actions (`TaskAside.test.tsx`):
- `it("should offer cancel and the worktree on a task at work")`, `it("should offer only delete on a backlog task")` (delete → board), `it("should still offer remove record on a task closed today")`, `it("should show an archived task without any move")`.
- Route and copy tests kept (`it("should set the route ...")`, `it("should copy a cancelled task into a new task")` …), located under Actions.

### 2. Real adapters

File attachment repository (`crates/factory-core/src/infrastructure/repositories/file_attachment_repository.rs`):
- `it_should_delete_an_attachment`: on a `TestFactoryDir`, the file is gone and the others are still listed.

### 3. Below the entry point

- `it_should_allow_detaching_only_in_the_backlog` (`crates/factory-core/src/domain/task/task.rs`): supports "Remove an image".
- `apps/desktop/src/task/task-documents.test.ts` (replaces `task-tabs.test.ts`): `it("should list documents in order and hide empty ones")`, `it("should count questions, findings and checks")`, `it("should open on the proposal only for a plan to judge")`, `it("should keep the document unless the need turns to a human one")`; supports "Documents".
- `apps/desktop/src/task/task-checklist.test.ts`: `it("should group checkbox lines under their headings")`, `it("should keep items before any heading")`; supports "Tasks document".
- `apps/desktop/src/task/phase-times.test.ts` (replaces `phase-path.test.ts`): `it("should sum each stay in a phase")`, `it("should list review revise and merging only once entered")`, `it("should say durations in days hours and minutes")`; supports "Side".
- `apps/desktop/src/task/state-card-text.test.ts`: `it("should head the needs you card by need")`, `it("should say which questions were asked")`, `it("should say when you will be asked by phase")`, `it("should say the side status by need")`; supports "State card by need" and "Side".
- `apps/desktop/src/task/pull-request-facts.test.ts`: `it("should mark each check")`, `it("should say the review and the branch")`; supports "Side".
- `apps/desktop/src/app/useAutosave.test.ts` (hook test, fake timers): `it("should save once after the pause")`, `it("should save on unmount")`, `it("should not save blank or unchanged text")`; supports "Editing the backlog request".

### 4. End to end

- `a backlog request is edited in place and its images removed` (`e2e-tests/tests/request-editor.spec.js`, new): add a task with an image by CLI; open it; "Edit", type, wait for "● Saved"; `factory status` shows the new description; "Remove 01-…png"; status lists no attachment; "Start planning".
- The existing specs moved to the new locators, each flow's assertions kept: `attachments.spec.js` (Plan → Proposal document, images in Your request), `build-progress.spec.js` (Tasks row "1 of 3"), `findings.spec.js` (Needs you card, Findings and Activity documents, "Phases" instead of "Phase path"), `happy-path.spec.js` ("All activity ▸", Proposal document), `live-updates.spec.js` and `plan-viewer.spec.js` (Proposal document), `refusals.spec.js`, `review.spec.js` ("All activity ▸"), `titles.spec.js` (edit in place instead of "Edit description").
