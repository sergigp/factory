## Review

- Polishes the board to `board-design.png`: e.g. Done today's merged row now reads `Closed · #29 Cancel a task at any time · ✓ Merged · $18.80 · [GitHub PR ↗] · 11:30` instead of `● Closed · #29 … · Merged · PR #59 ↗ · 11:30`.
- Cost comes from one new task JSON field `cost_usd` (from the stored `usage`), not from reading each task's timeline on the board.
- Board-only PR control `PullRequestButton`, not a change to `PullRequestLink`: the Archive (and the task screen) keep "PR #<n> ↗", out of scope.
- New badge look scoped to `.board` and the board's top bar, not to `PhaseBadge` globally: the task screen keeps its badges until its own redesign.
- Activity rows stay one `<button>` each, the `#n` only styled as a link, not a nested link: no nested interactive elements, Enter already opens.
- Project menu list opens left-aligned in the board's top bar (it now sits on the left); the Archive's top bar (`TopBarLinks`) is untouched.
- New/changed types: `TaskView.cost_usd` (Rust), `Task.cost_usd`, `ActivityWhat`, `ActivityRow` (loses `phase`), `ActivityTone`, `DoneOutcome`; removed `BoardCounts`, `boardCounts`, `countsText`. New tokens `--shadow-tab`, `--radius-row`.
- API: task views gain `cost_usd` (additive, null without usage); storage and CLI text unchanged.
- Out of scope: task screen, Archive, New task dialog, section order/contents, icons beyond the GitHub mark, Activity wording ("5 questions for you" stays; the design's "Asked 5 questions" is illustrative).
- Assumptions: cost 0 is shown as nothing (no session reported a cost yet); a running card's cost is the ended sessions' sum (the live session counts once it ends); a closed task whose PR closed unmerged shows no outcome; move notes are derived from the history event (table in the spec); the Board tab badge counts this project's Needs you only.
- Decided while building: the task screen's pull request card ("Pull request #<n>", "Open on GitHub ↗") is left as it is, not given a "PR #<n> ↗" link, since it has had none since its redesign; only the Archive shows that link.
- Decided while building: the project menu's letter mark and borderless look also show on the Archive's top bar (one `ProjectMenu`), not a board-only variant; the red and long-wait edge of a Needs you card is drawn over the card, not as a wider border, so titles line up.
- Risks: wide UI churn breaks many existing assertions (badges in Activity, "PR #n" names, top bar counts); the e2e happy path must change with it.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types the change touches
---
classDiagram
  class TaskView { cost_usd: Option~u64~ }
  class Task { cost_usd?: number | null }
  class ActivityRow { at; number; title; what }
  class ActivityWhat { text+tone | move+note }
  class ActivityTone { needs | failure | plain }
  class DoneOutcome { merged | cancelled }
  class BoardCounts
  TaskView ..> Task : JSON
  ActivityRow --> ActivityWhat
  ActivityWhat --> ActivityTone
  class TaskView:::changed
  class Task:::changed
  class ActivityRow:::changed
  class ActivityWhat:::changed
  class ActivityTone:::new
  class DoneOutcome:::new
  class BoardCounts:::removed
  classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
  classDef changed fill:#fff1c2,stroke:#b58900,color:#000
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000
```

## Types & Signatures

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … every existing field unchanged …
    /// The task's cost in dollars; null while its record has no usage.
    #[serde(default, with = "micro_dollars::option")]
    pub cost_usd: Option<u64>,
}
// impl From<Task> for TaskView: cost_usd = task.usage.map(|usage| usage.cost_micros())
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task {
  // … unchanged …
  /** What its agents cost, in dollars; null without recorded usage, absent from older servers. */
  readonly cost_usd?: number | null;
}

// apps/desktop/src/board/cost-text.ts
/** "$9.40"; undefined when null, 0 or absent. */
export function costText(usd: number | null | undefined): string | undefined;

// apps/desktop/src/board/ended-text.ts  (replaces wasMerged)
export type DoneOutcome = Extract<ArchiveOutcome, "merged" | "cancelled">;
export function doneOutcome(task: Task): DoneOutcome | undefined;

// apps/desktop/src/board/activity-rows.ts
export type ActivityTone = "needs" | "failure" | "plain";
export type ActivityWhat =
  | { readonly kind: "text"; readonly text: string; readonly tone: ActivityTone }
  | { readonly kind: "move"; readonly from: Phase; readonly to: Phase; readonly note: string | undefined };
export interface ActivityRow {
  readonly at: string;
  readonly number: number | undefined;
  readonly title: string;
  readonly what: ActivityWhat; // `phase` removed
}

// apps/desktop/src/board/board-sections.ts
// removed: BoardCounts, boardCounts, countsText

// apps/desktop/src/board/TopBar.tsx
interface Props { projects: ProjectBoard[]; project: ProjectBoard; needYou: number; scheduler: SchedulerStatus | null; onProject(name: string): void }
export function TopBar(props: Props): JSX.Element; // ProjectMenu · divider · BoardTabs · spacer · ⚙ Settings · + New task

// apps/desktop/src/board/BoardTabs.tsx
/** <nav aria-label="Screens">: "Board" (aria-current="page", amber count unless 0) and "Archive". */
export function BoardTabs({ needYou }: { needYou: number }): JSX.Element;

// apps/desktop/src/board/PullRequestButton.tsx
/** <a> with button look: GitHubMark 14px, "PR ↗" ("Open PR ↗" for "card"), title "Open the pull request on GitHub"; null without a url. */
export function PullRequestButton({ url, size }: { url: string | null; size: "row" | "card" }): JSX.Element | null;

// apps/desktop/src/ui/GitHubMark.tsx
export function GitHubMark({ size }: { size?: 12 | 14 }): JSX.Element; // default 12, as today

// apps/desktop/src/ui/PhaseMove.tsx
/** [From] → [To] as two PhaseBadges. */
export function PhaseMove({ from, to }: { from: Phase; to: Phase }): JSX.Element;
```

```css
/* apps/desktop/src/App.css (:root) */
--shadow-tab: 0 1px 2px rgba(0, 0, 0, 0.08);
--radius-row: 6px;
```

## Call Stack

Top bar:
- `Board` → `boardSections(tasks, project, status, now)` → `TopBar({ needYou: sections.needsYou.length, … })`
  - → `ProjectMenu({ projects, current, scheduler, onSelect })` (mark = first letter of `current`, aria-hidden)
  - → `BoardTabs({ needYou })` → "Archive" `app.go({ name: "archive" })`
  - → ⚙ button `app.show({ name: "settings" })`; "+ New task" `app.show({ name: "new-task" })`

Rows (Pull requests, Queue, Done today, Running):
- `PullRequestsSection` → `PhaseBadge(phase)` → `TaskTitle(task)` → `checksSummary` / `reviewStateText` → `costText(task.cost_usd)` → `PullRequestButton({ url, size: "row" })` → `waited(updated_at, now)`
- `QueueSection` → … → `costText(row.task.cost_usd)` → `waited(waiting_since, now)`
- `DoneTodaySection` → … → `doneOutcome(task)` → `OutcomeBadge({ outcome })` → `costText` → `PullRequestButton` → `timeOfDay(updated_at)`
- `RunningCard` → `elapsed(agent_started_at, now)` + `costText(task.cost_usd)` joined with " · "
- `NeedsYouCardView` → `SecondaryMove` → for `open-pull-request`: `PullRequestButton({ url, size: "card" })`; else `TextLink`

Activity:
- `ActivityColumn` → `activityRow(entry)` → `historyWhat(entry)` → `{ kind: "move", note: moveNote(entry) }` | `said(text, tone)`
  - move → `<PhaseMove from to />` + `<span>note</span>`; text → `<span data-tone>text</span>`; row `<button>` with `#n`, hover ›

Server:
- `GET /projects/{project}/tasks` → `TaskListView::all(summaries)` → `TaskView::from(TaskSummary)` → `TaskView::from(Task)` → `cost_usd: task.usage.map(|u| u.cost_micros())` → serialised as dollars via `micro_dollars::option`
- fake: `createFakeFactory().board()` → `{ ...task.task, cost_usd: usageOf(task).costUsd, … }`

## Test Plan

1. Through the entry point

   Task cost in the task view (`crates/factory-server/src/http/tests.rs`):
   - `it_should_answer_the_board_with_task_costs`: a task whose usage sums $9.40 → `cost_usd` `Some(9_400_000)` in the `TaskListView`.
   - `it_should_answer_no_cost_for_a_task_without_usage`: a record stored without `usage` → `cost_usd` `None`.

   Top bar (`apps/desktop/src/board/Board.test.tsx`, `ProjectMenu.test.tsx`):
   - `it("should show the board and archive tabs with the board current")`: nav holds "Board" (`aria-current="page"`) and "Archive".
   - `it("should badge the board tab with the tasks that need you")`: 3 in Needs you → badge "3" in the Board tab.
   - `it("should show no badge on the board tab if nothing needs you")`.
   - `it("should not show the counts in the top bar")`: no "need you", "agents running", "queued", "done today" in the banner (replaces the counts test).
   - `it("should open the settings dialog from its icon button")`: button named "Settings" shows "⚙" and opens settings.
   - `it("should show the project's first letter before its name")` (ProjectMenu): mark "f", button name starts with "factory".

   Pull request buttons (`PullRequestsSection.test.tsx`, `DoneTodaySection.test.tsx`, `NeedsYouSection.test.tsx`):
   - `it("should show the pull request button without its number")`: link "PR ↗", GitHub svg, title "Open the pull request on GitHub", row has no "#48".
   - `it("should open the pull request from its button")`.
   - `it("should show merged and the pull request button for a merged task")`: "✓ Merged", link "PR ↗", no "Merged" badge.
   - `it("should show cancelled and the cancelled badge for a cancelled task")`: "Cancelled" badge, "✕ Cancelled", no link.
   - `it("should show no outcome if the pull request closed without a merge")`.
   - `it("should offer to open the pull request of a review waiting for approval")`: link "Open PR ↗", no "#42" in it.

   Costs (`PullRequestsSection.test.tsx`, `QueueSection.test.tsx`, `RunningSection.test.tsx`, `NotStartedSection.test.tsx`):
   - `it("should show a pull request's cost before its time")`: "$25.24" then "12 m".
   - `it("should show a queued task's cost")`: "$3.80".
   - `it("should show the cost beside the agent's time")`: "21 m · $9.40".
   - `it("should show only the time if the cost is not known")`: "5 m", no "$".
   - `it("should not show a backlog task's cost")`.

   Task numbers (`Board.test.tsx`):
   - `it("should show the number apart from the title")`: title button "#53 Board redesign" holds "#53" as its own element.

   Activity (`ActivityColumn.test.tsx`):
   - `it("should show a phase move as two phase badges and its note")`: "Verification" badge, "→", "Publishing" badge, "queued".
   - `it("should show other events as text without a phase badge")`: "Run failed: exit 1", no badge in the row.
   - `it("should open the task of an activity row with the keyboard")`: Tab to the row, Enter → task screen.

3. Below the entry point
   - `apps/desktop/src/board/cost-text.test.ts` — `it("should write dollars with two decimals")` ("$9.40", "$23.10", "$0.86"); `it("should say nothing if the cost is null, zero or absent")`. Supports Costs.
   - `apps/desktop/src/board/ended-text.test.ts` — `it("should say merged, cancelled or nothing")`. Supports Pull request buttons.
   - `apps/desktop/src/board/activity-rows.test.ts` — `it("should note a merge, a move by you, a plan waiting for you and a queued move")`; `it("should leave a move without a note")`; `it("should tone what left a task waiting amber and failures red")`; `it("should tone other events plain")`. Supports Activity.

4. End to end
   - `e2e-tests/tests/happy-path.spec.js` (existing step): Done today shows "✓ Merged" and the link "PR ↗" (was "Merged" and `PR #\d+ ↗`).
