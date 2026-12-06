## Review

- Section membership from the server's `waits_on` plus the scheduler's queue (`sectionOf`), not from `needOf`'s "waiting on you": a queued task with a problem is a Queue row with its note, as the brief says; an agent's task with no agent and no queue entry (or a project not ready) goes to Needs you so no task disappears.
- "Retry" on a failed run resumes it with an empty `answer` (the factory then starts the agent), not `run`: the factory refuses to run a blocked task.
- "Waiting since" is the task's `updated_at` (the factory stamps it when the task blocks), not `phase_clock`, which only exists in agent phases; "longer than usual" is a fixed table (planning 4 h, ready to build and review 24 h, others 8 h), not statistics the API does not have.
- Queue "Move up/down" on the board moves to the place of the previous/next row of this project (skipping other projects' rows), not ±1 in the whole queue, which could swap with an invisible row and look like nothing happened.
- Inter bundled with `@fontsource-variable/inter` (fonts only, no runtime code), not a `font-family` stack that falls back to the system font where Inter is not installed.
- Design library = CSS variables and classes in `App.css` plus three small components in a new `src/ui/` (`PhaseBadge`, `SectionHeader`, `LogBox`); buttons, cards and rows stay CSS classes. Repository layout wins over `frontend.md`'s `lib/`/`components/`: logic stays as kebab-case `.ts` next to the PascalCase components in `board/`.
- "Earlier activity ▸" reads with `before` = oldest shown + 1 ms and drops entries read twice, not `before` = oldest shown, which skips entries sharing the oldest time; it is offered while the last page was full and added something new, so a full page of one millisecond cannot loop.
- Done today says "✓ merged · PR #n" only when `pull_request_status.state` is `merged`, "✓ closed · PR #n" otherwise, not "merged" for any closed task with a pull request.
- New types: `SectionName`, `BoardSections`, `QueueRow`, `BoardCounts`, `NeedsYouCard`, `NeedsYouMove`, `ActivityFilter`, `ActivityRow`, `ActivityFeed`; components `TopBar`, `NeedsYouSection`, `RunningSection`, `PullRequestsSection`, `QueueSection`, `NotStartedSection`, `DoneTodaySection`, `ActivityColumn`, `TaskTitle`; `TaskCard` and `WaitingStrip` removed, their pull request buttons moved to `task/PullRequestActions.tsx`. The fake says `waits_on` as the server does (review/merging → `pull-request`, approval → `human`).
- No HTTP API, CLI or stored format change. Out of scope: archive, drafts, project menu summaries and notifications (still on `isWaitingOnYou`), a perfect look for the task screen and dialogs.
- Risks: every e2e spec locates tasks by phase column or the strip and must move to the sections; seeding more fake tasks can shift counts in existing tests (add tasks, do not change existing ones); project menu "<n> waiting on you" can differ from "Needs you" by queued tasks with a problem.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: The board's pieces and the logic each one reads
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Board:::changed
  class TopBar:::new
  class BoardSections:::new {
    needsYou: Task[]
    running: Task[]
    pullRequests: Task[]
    queue: QueueRow[]
    notStarted: Task[]
    doneToday: Task[]
  }
  class QueueRow:::new {
    task: Task
    entry: QueueEntry
    position: number
  }
  class NeedsYouCard:::new {
    line: string
    failure: boolean
    longWait: boolean
    moves: NeedsYouMove[]
  }
  class NeedsYouSection:::new
  class QueueSection:::new
  class ActivityColumn:::new
  class ActivityFeed:::new
  class ActivityRow:::new
  class TaskCard:::removed
  class WaitingStrip:::removed
  Board --> BoardSections : boardSections()
  Board --> TopBar
  Board --> NeedsYouSection
  Board --> QueueSection
  Board --> ActivityColumn
  BoardSections *-- QueueRow
  NeedsYouSection --> NeedsYouCard : needsYouCard()
  ActivityColumn --> ActivityFeed : useActivity()
  ActivityColumn --> ActivityRow : activityRow()
```

```mermaid
---
title: The Activity column reads pages and follows the factory
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Col as ActivityColumn
    participant Feed as useActivity
  end
  box Unchanged
    participant F as factory
  end
  Col->>Feed: useActivity(project)
  Feed->>F: activity(project, {limit: 30})
  alt read fails
    F-->>Feed: Error(message)
    Feed-->>Col: loaded = failed(message)
  else read
    F-->>Feed: entries (newest first)
    Feed-->>Col: loaded = entries, hasEarlier = (entries.length == 30)
  end
  Col->>Feed: loadEarlier()
  Feed->>F: activity(project, {before: earlierPageBefore(oldest) = oldest.at + 1 ms, limit: 30})
  F-->>Feed: older entries (some already shown)
  Feed-->>Col: entries + older, each once, hasEarlier = (older.length == 30 and added > 0)
  F-->>Feed: onChange()
  Feed->>F: activity(project, {limit: 30})
  Feed-->>Col: first page replaced, earlier pages kept
```

## Types & Signatures

```css
/* apps/desktop/src/App.css: the design library, every value from board-design.png */
:root {
  --font: "Inter Variable", system-ui, sans-serif;
  --ground; --surface; --surface-sunken; --border; --border-strong; --text; --text-muted;
  --needs-ground; --needs-border; --needs-text;          /* amber */
  --failure; --failure-ground; --failure-border;          /* red */
  --running; --running-ground;                            /* green */
  --phase-<phase>-text; --phase-<phase>-ground;           /* backlog, planning, ready-to-build, building, verification,
                                                             publishing, review, revise, merging, closed, cancelled */
  --log-ground; --log-text;                               /* the dark log box */
  --radius-s; --radius-m; --radius-l;
  --space-1 … --space-6;
  --font-size-xs; --font-size-s; --font-size-m; --font-size-l;
  --weight-regular; --weight-medium; --weight-bold;
}
/* Building blocks: .badge.badge-<phase>, .button, .button.primary, .section-header (+ .hint), .card,
   .card.needs, .card.failure, .row, .rows, .log-box, .board (two columns, 360px Activity),
   @media (max-width: 1099px) { Activity under the sections } */
```

```ts
// apps/desktop/src/main.tsx
import "@fontsource-variable/inter";
```

```tsx
// apps/desktop/src/ui/PhaseBadge.tsx
export function PhaseBadge({ phase }: { phase: Phase }): JSX.Element;

// apps/desktop/src/ui/SectionHeader.tsx
/** "<title> <hint>" as an h2 and a muted span, with what the header offers on the right. */
export function SectionHeader({ title, hint, children }: { title: string; hint: string; children?: ReactNode }): JSX.Element;

// apps/desktop/src/ui/LogBox.tsx
export function LogBox({ label, children }: { label: string; children: ReactNode }): JSX.Element;
```

```ts
// apps/desktop/src/board/board-sections.ts
export type SectionName = "needs-you" | "running" | "pull-requests" | "queue" | "not-started" | "done-today";

/** A queued task of the project, with its entry and its 0-based place in the whole queue. */
export interface QueueRow {
  readonly task: Task;
  readonly entry: SchedulerStatus["queue"][number];
  readonly position: number;
}

export interface BoardSections {
  readonly needsYou: readonly Task[];      // the factory's order
  readonly running: readonly Task[];       // oldest agent start first
  readonly pullRequests: readonly Task[];  // latest update first
  readonly queue: readonly QueueRow[];     // the scheduler's order
  readonly notStarted: readonly Task[];    // latest update first
  readonly doneToday: readonly Task[];     // latest update first
}

export interface BoardCounts {
  readonly needYou: number;
  readonly agentsRunning: number;
  readonly pullRequestsOpen: number;
  readonly queued: number;
  readonly doneToday: number;
}

export function sectionOf(task: Task, queued: boolean, now: Date): SectionName | undefined;
export function boardSections(tasks: readonly Task[], project: string, scheduler: SchedulerStatus | null, now: Date): BoardSections;
/** pullRequestsOpen counts tasks in review, revise or merging. */
export function boardCounts(sections: BoardSections, tasks: readonly Task[]): BoardCounts;
/** ["3 need you", "2 agents running · 2 pull requests open · 3 queued · 2 done today"]. */
export function countsText(counts: BoardCounts): readonly [lead: string, rest: string];
/** Each other project with tasks in its Needs you, and how many. */
export function waitingElsewhere(projects: readonly ProjectBoard[], current: string, scheduler: SchedulerStatus | null, now: Date): readonly { name: string; waiting: number }[];
```

```ts
// apps/desktop/src/board/needs-you.ts
export type NeedsYouMove =
  | "answer" | "decide-findings" | "decide-plan-gap" | "build" | "review-plan"
  | "approve" | "open-pull-request" | "see-what-failed" | "retry" | "start-agent";

export interface NeedsYouCard {
  /** "<why> · waiting <t>" or, for a failure, "<reason>[ (failed check: C)] · gave up <ago>". */
  readonly line: string;
  readonly failure: boolean;
  readonly longWait: boolean;
  /** The main move first, then at most one secondary, each with its button's label. */
  readonly moves: readonly { readonly move: NeedsYouMove; readonly label: string }[];
}

export const USUAL_WAIT_HOURS: Partial<Record<Phase, number>>; // planning 4, ready-to-build 24, review 24; others 8
export function needsYouCard(task: Task, readiness: Readiness, now: Date): NeedsYouCard;
export function isLongWait(task: Task, now: Date): boolean;
/** "42" from ".../pull/42"; undefined otherwise. */
export function pullRequestNumber(url: string | null): string | undefined;
```

```ts
// apps/desktop/src/board/pull-request-text.ts
/** "watching for CI and review comments", "waiting for GitHub to check for conflicts",
 * "the factory watches the pull request" (review), "merges when CI is green" (merging). */
export function pullRequestWaitLine(task: Task): string;
/** ["✓ 2", "1 running", "1 failed"], zeros left out; [] without a status. */
export function checksSummary(status: PullRequestStatus | null | undefined): readonly string[];
/** "no review yet" | "approved" | "changes requested"; undefined without a status. */
export function reviewStateText(status: PullRequestStatus | null | undefined): string | undefined;

// apps/desktop/src/board/running-progress.ts
/** "plan task <min(done + 1, total)> of <total>" while building with plan progress, "round <failed_gates + 1>" otherwise. */
export function runningProgress(task: Task): string;

// apps/desktop/src/board/ended-text.ts
/** "✓ merged · PR #41" when pull_request_status.state is "merged", "✓ closed · PR #41" with a pull request in any
 * other state or none read, "✓ closed" without a pull request, "✕ cancelled". */
export function endedText(task: Task): string;

// apps/desktop/src/board/queue-moves.ts
/** The position "Move up" sends row `index` to: the previous row's; undefined for the first. */
export function moveUpPosition(rows: readonly QueueRow[], index: number): number | undefined;
export function moveDownPosition(rows: readonly QueueRow[], index: number): number | undefined;
/** Where the drop line goes on the row dragged over: before it when dragging up, after it when dragging down. */
export function dropLineSide(dragged: number, over: number): "before" | "after";
```

```ts
// apps/desktop/src/board/activity-rows.ts
export type ActivityFilter = "all" | "needs-you" | "phase-moves" | "failures";
export const ACTIVITY_FILTERS: readonly { filter: ActivityFilter; label: string }[]; // All, Needs you, Phase moves, Failures

export interface ActivityRow {
  readonly at: string;
  /** The task's title, or its slug. */
  readonly title: string;
  readonly what: string;
  /** Shown in its colour after `what`; undefined for closed and cancelled. */
  readonly phase: Phase | undefined;
}

export function activityRow(entry: ActivityEntry): ActivityRow;
export function matchesFilter(entry: ActivityEntry, filter: ActivityFilter): boolean;
/** The `before` that reads the page under `oldest`: its time + 1 ms as an ISO string, so the entries sharing its
 * time are read again (and dropped as already shown), not skipped. */
export function earlierPageBefore(oldest: ActivityEntry): string;
```

```ts
// apps/desktop/src/app/useActivity.ts
export const ACTIVITY_PAGE = 30;

export interface ActivityFeed {
  readonly loaded: Loaded<readonly ActivityEntry[]>;
  /** Whether the last page read was full and added an entry not shown before. */
  readonly hasEarlier: boolean;
  loadEarlier(): void;
}

/** The project's activity, the first page read again whenever the factory changes, earlier pages kept. */
export function useActivity(project: string): ActivityFeed;
```

```tsx
// apps/desktop/src/board/Board.tsx (rewritten; same props)
export function Board({ projects, project, onProject }: Props): JSX.Element;

// apps/desktop/src/board/TopBar.tsx
export function TopBar({ projects, project, counts, scheduler, onProject }: {
  projects: ProjectBoard[]; project: ProjectBoard; counts: BoardCounts; scheduler: SchedulerStatus | null; onProject(name: string): void;
}): JSX.Element;

// apps/desktop/src/board/TaskTitle.tsx
/** The title button opening the task, or the "Naming the task…" skeleton. */
export function TaskTitle({ task }: { task: Task }): JSX.Element;

// apps/desktop/src/board/NeedsYouSection.tsx
export function NeedsYouSection({ tasks, readiness, elsewhere, onProject }: {
  tasks: readonly Task[]; readiness: Readiness; elsewhere: readonly { name: string; waiting: number }[]; onProject(name: string): void;
}): JSX.Element | null;

// apps/desktop/src/board/RunningSection.tsx
export function RunningSection({ tasks, scheduler }: { tasks: readonly Task[]; scheduler: SchedulerStatus | null }): JSX.Element | null;

// apps/desktop/src/board/PullRequestsSection.tsx
export function PullRequestsSection({ tasks }: { tasks: readonly Task[] }): JSX.Element | null;

// apps/desktop/src/board/QueueSection.tsx
export function QueueSection({ rows }: { rows: readonly QueueRow[] }): JSX.Element | null;

// apps/desktop/src/board/NotStartedSection.tsx
export function NotStartedSection({ tasks, readiness }: { tasks: readonly Task[]; readiness: Readiness }): JSX.Element | null;

// apps/desktop/src/board/DoneTodaySection.tsx
export function DoneTodaySection({ tasks }: { tasks: readonly Task[] }): JSX.Element | null;

// apps/desktop/src/board/ActivityColumn.tsx
export function ActivityColumn({ project }: { project: string }): JSX.Element;

// apps/desktop/src/board/LiveTail.tsx (unchanged signature; rendered inside LogBox)

// apps/desktop/src/task/PullRequestActions.tsx (moved from board/TaskCard.tsx, unchanged)
export function OpenPullRequest({ task }: { task: Task }): JSX.Element;
export function PublishedActions({ task }: { task: Task }): JSX.Element;

// Removed: apps/desktop/src/board/TaskCard.tsx, apps/desktop/src/board/WaitingStrip.tsx (and their tests);
// task-text.ts's queueLabel, waitingSentence, endedLabel, buildProgressText once unused (with their tests).
```

```ts
// apps/desktop/src/api/fake-task.ts
/** waits_on as the server says it: terminal → "nobody"; blocked, backlog, ready-to-build or review waiting for
 * approval → "human"; review or merging → "pull-request"; otherwise "agent". */
export function settle(fake: FakeTask): FakeTask;

// apps/desktop/src/api/fake-seed.ts: added tasks (existing ones unchanged)
// todo-cli: a planning task with its agent running and a current log; a review task waiting for approval
// (pull/42); sort-by-created-date gains a pull_request_status (2 passed, 1 pending, no review); a merging
// task (3 passed, approved); a task closed today with pull/41 and pull_request_status.state "merged"; a task
// cancelled today.
```

## Call Stack

Board render:
- `App` → `Board({ projects, project, onProject })`
  - `useScheduler()`, `useNow()`
  - `boardSections(project.tasks, project.name, scheduler, now)`
    - per task: `sectionOf(task, queueEntry(scheduler, project.name, task.slug) !== null, now)`
    - `queue` rows from `scheduler.queue`, filtered to `project.name`, `position` = index in the whole queue
  - `boardCounts(sections, project.tasks)` → `TopBar({ …, counts })` → `countsText(counts)`, `agentsAtWork(…)`, `claudeUsageText(…)`, `ProjectMenu`
  - `project.error` notice, `ProjectNotReady`; with no task `EmptyProject` instead of what follows
  - `NeedsYouSection({ tasks: sections.needsYou, readiness, elsewhere: waitingElsewhere(projects, project.name, scheduler, now), onProject })`
  - `RunningSection`, `PullRequestsSection`, `QueueSection({ rows: sections.queue })`, `NotStartedSection`, `DoneTodaySection`
  - `ActivityColumn({ project: project.name })`

Needs you move:
- `NeedsYouSection` → per task `needsYouCard(task, readiness, now)` → `needOf(task, readiness, null)` → `line`, `failure`, `isLongWait(task, now)`, `moves`
- click by `move`:
  - `answer`, `decide-findings`, `decide-plan-gap`, `review-plan`, `see-what-failed` → `app.go({ name: "task", slug })`
  - `build` → `app.act(() => approvePlan(app.project, slug))` → `factory.build`
  - `approve` → `app.act(() => factory.approve(app.project, slug))`
  - `open-pull-request` → `openOutside(task.pull_request_url)`, a failure → `app.notify(message)`
  - `retry` → `app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment: "" }))` → `factory.answer`
  - `start-agent` → `app.act(() => factory.run(app.project, slug))`
  - a refusal → `app.act` → refusal banner

Running card:
- `RunningSection` → hint `"<scheduler.running.length> of <scheduler.max_agents> agent slots busy"` (no hint numbers while the scheduler is unknown: "agent slots busy")
- per task: `PhaseBadge`, `runningProgress(task)`, `elapsed(task.agent_started_at, now)` when valid, `TaskTitle`, `LogBox` → `LiveTail({ project, slug, log: task.current_log })` keyed by `current_log`
- "Open task" → `app.go({ name: "task", slug })`; "Full log" → `app.show({ name: "log", slug, log: task.current_log })`

Queue reorder:
- `QueueSection` → drag state `{ dragged: index, over: index }`
  - `onDragStart(i)` → dragged = i; `onDragOver(j)` → over = j, line at `dropLineSide(i, j)`; `onDragEnd` → cleared
  - `onDrop(j)` → `app.act(() => factory.moveInQueue(row_i.entry.project, row_i.entry.task, rows[j].position))`
  - "Move <task> up/down" → `moveUpPosition(rows, i)` / `moveDownPosition(rows, i)` → `factory.moveInQueue(…)`
  - "Whole queue" → `app.show({ name: "queue" })` → `QueueDialog`

Activity:
- `ActivityColumn` → `useActivity(project)` → `factory.activity(project, { limit: ACTIVITY_PAGE })`, again on `factory.onChange`
  - "Earlier activity ▸" → `loadEarlier()` → `factory.activity(project, { before: earlierPageBefore(oldest), limit: ACTIVITY_PAGE })` → merged with the entries shown, each once (by its JSON), newest first → `hasEarlier = older.length === ACTIVITY_PAGE && added > 0`
- filter buttons (`aria-pressed`) → `entries.filter((entry) => matchesFilter(entry, filter))` → `activityRow(entry)` → time `timeOfDay(at)`, bold title, `what`, phase name in `--phase-<phase>-text`
  - `what`: history move → "moved to" (closed → "closed", cancelled → "cancelled", no phase); other history → `historySentence(entry)` without its final "."; session → "agent started"; gate → "checks passed in" / "checks failed in"; run-failed → "run failed: <message>"

## Test Plan

Group 1, component tests (Vitest + Testing Library on the fake factory, `renderInApp(<Board …/>)` unless said):

`apps/desktop/src/api/fake-factory.test.ts`
1. `it("should say a review waiting for approval waits on the human")`.
2. `it("should say a task in review or merging waits on its pull request")`.

`apps/desktop/src/board/Board.test.tsx` (rewritten)
3. `it("should show the sections in order with their hints")`: with the seed, the regions are Needs you, Running, Pull requests, Queue, Not started, Done today, each with its hint.
4. `it("should leave out a section with no task")`: no task in review or merging → no Pull requests region.
5. `it("should put each task in the section that takes it")`: every seeded todo-cli task's title, by region, as one whole-value map.
6. `it("should put a revise task in Running while its agent runs and in Queue while it waits")`.
7. `it("should put a review waiting for approval in Needs you")`.
8. `it("should put an agent's task with no agent and no queue entry in Needs you")`.
9. `it("should show the counts in the top bar")`: "<n> need you" bold, then the rest, each count as the seed's sections give it.
10. `it("should show the agents at work and the Claude usage in the top bar")`.
11. `it("should offer the project menu, Settings and New task and no Queue button")`.
12. `it("should open the settings and new task dialogs from the top bar")`.
13. `it("should show the project error and the not-ready notice above the sections")`.
14. `it("should show the empty project in place of the sections")`.
15. `it("should show a skeleton while a title is made, and the title once made")`.

`apps/desktop/src/board/NeedsYouSection.test.tsx`
16. `it("should offer to answer the questions of a task")`: line "<n> questions from the planner · waiting <t>", "Answer <n> questions" goes to the task.
17. `it("should offer to decide the findings of a task")`.
18. `it("should offer to decide a plan gap")`.
19. `it("should build a task ready to build")`: "Build" moves the fake's task to building; "Review plan" goes to the task.
20. `it("should approve a pull request waiting for approval")`: the fake's task is approved.
21. `it("should open the pull request of a review waiting for approval")`: "Open PR #42 ↗" opens the URL outside (fake shell).
22. `it("should show a failed run as a failure with see what failed and retry")`: failure styling, the line with failed checks and "gave up <ago>".
23. `it("should resume a failed run with nothing answered on retry")`: the fake's task is unblocked with an empty answer.
24. `it("should start the agent of an idle task")`.
25. `it("should offer no move on a task whose project is not ready")`.
26. `it("should show a refused move in the refusal banner")`.
27. `it("should warn on a task waiting longer than usual")`.
28. `it("should announce other projects' waiting tasks and switch to them")`.
29. `it("should show only other projects' waiting tasks if nothing here needs you")`.

`apps/desktop/src/board/RunningSection.test.tsx` (the live tail tests move here from `TaskCard.test.tsx`)
30. `it("should show a running task's progress, time and title")`.
31. `it("should show the round of a task without plan progress")`.
32. `it("should say how many agent slots are busy")`.
33. `it("should show the last tool calls and messages of a running agent")`.
34. `it("should show no live tail if the log cannot be followed")`.
35. `it("should stop following the log once the agent stops")`.
36. `it("should follow the new log when the current log changes")`.
37. `it("should open the full log")`: `asked.dialogs` holds `{ name: "log", slug, log }`.
38. `it("should open the task from its card")`.

`apps/desktop/src/board/PullRequestsSection.test.tsx`
39. `it("should show a review's wait, checks, review state and link")`.
40. `it("should show a merging task's wait")`.
41. `it("should show no checks if the pull request was not read yet")`.
42. `it("should open the pull request outside the app")`.

`apps/desktop/src/board/QueueSection.test.tsx`
43. `it("should number this project's queued tasks by their place in the whole queue")`.
44. `it("should note a paused or failed queued task and its wait")`.
45. `it("should move a task by dragging it onto another")`: `moveInQueue` with the target's position; rows follow the fake's order.
46. `it("should show a drop line while dragging over a row")`: shown on dragOver, gone on dragEnd.
47. `it("should move a task up and down past another project's task")`.
48. `it("should not move the first task up nor the last down")`.
49. `it("should show the refusal and keep the order if a move is refused")`.
50. `it("should open the whole queue")`: `asked.dialogs` holds `{ name: "queue" }`.

`apps/desktop/src/board/NotStartedSection.test.tsx`
51. `it("should start planning a backlog task")`.
52. `it("should not start planning while the project is not ready")`.

`apps/desktop/src/board/DoneTodaySection.test.tsx`
53. `it("should show the tasks closed or cancelled today and how they ended")`.
54. `it("should leave out tasks closed before today")`.
103. `it("should say closed, not merged, for a pull request that was not merged")`: a task closed today whose pull request state is `closed` reads "✓ closed · PR #n".

`apps/desktop/src/board/ActivityColumn.test.tsx`
55. `it("should list the project's activity newest first")`.
56. `it("should show a new entry when the factory changes")`.
57. `it("should say there is no activity")`.
58. `it("should fail to show the activity if it cannot be read")`.
59. `it("should show only failures if filtered by failures")`: the filter button is pressed.
60. `it("should show only what left a task waiting on you if filtered by needs you")`.
61. `it("should show only history entries if filtered by phase moves")`.
62. `it("should load earlier activity")`: 45 entries → 30, then 45 and no "Earlier activity ▸".
102. `it("should not lose the entries that share the oldest time when loading earlier activity")`: 40 entries, the 30th to 33rd at the same millisecond → after "Earlier activity ▸" all 40 listed once, and the request's `before` is that time + 1 ms.

`apps/desktop/src/App.test.tsx`
63. `it("should open the queue dialog from the board's queue section")` (replaces "…from the board's top bar").

Group 3, logic tests:

`apps/desktop/src/board/board-sections.test.ts`
64. `it("should take only the tasks closed or cancelled today in done today")`.
65. `it("should put a task whose agent runs in running whatever its phase")`.
66. `it("should number queue rows by their place in the whole queue")`.
67. `it("should count the top bar from the sections")`.

`apps/desktop/src/board/needs-you.test.ts`
68. `it("should say why and since when a task needs you, by need")`: one whole-value table over every need.
69. `it("should find a long wait by phase")`.
70. `it("should read a pull request number from its url")`.

`apps/desktop/src/board/pull-request-text.test.ts`
71. `it("should summarise the checks without zeros")`.
72. `it("should say the review state")`.
73. `it("should say what the factory waits for")`.

`apps/desktop/src/board/running-progress.test.ts`
74. `it("should say the plan task in hand, capped at the total")`.
75. `it("should say the round without plan progress")`.

`apps/desktop/src/board/ended-text.test.ts`
76. `it("should say how a task ended")`.
104. `it("should say merged only when the pull request state is merged")`: whole-value table over merged, closed, open and no status, with and without a pull request, and cancelled.

`apps/desktop/src/board/queue-moves.test.ts`
77. `it("should move to the previous or next row's place")`.
78. `it("should put the drop line before a row above and after a row below")`.

`apps/desktop/src/board/activity-rows.test.ts`
79. `it("should say what each kind of entry did")`.
80. `it("should keep the entries each filter takes")`.
105. `it("should read the earlier page from a millisecond after the oldest entry")`: an entry at 10:00:00.000Z gives "2026-…T10:00:00.001Z".

Group 4, end to end (`e2e-tests/tests/`, existing tests moved from the phase columns and the strip to the sections):

81. `queue.spec.js` 'the user drags a task to the front of the queue and the scheduler takes it first': drags in the board's Queue section; "Whole queue" opens the dialog.
82. `live-tail.spec.js` "a running agent's card shows its live tail": the card is in Running; the task then shows in Needs you (ready to build).
83. `build-progress.spec.js` 'the board and the task follow a build as it ticks its tasks': Running card reads "plan task …"; it leaves Running at the end.
84. `happy-path.spec.js` 'a task goes from the board to a pull request the factory merges, and is closed': Not started "Plan", Needs you moves, Done today "✓ merged".
85. `cancel.spec.js` 'a task whose agent is at work is cancelled from its screen and shows in Closed': shows in Done today "✕ cancelled".
86. `findings.spec.js` 'a finding decided as "fix" is fixed and the pull request waits for a person': Needs you "Decide 1 finding"; the review waiting for a person in Needs you.
87. `findings.spec.js` 'a finding decided as "change the plan" sends the task back to planning': Needs you "Decide" on the plan gap.
88. `review.spec.js` 'a review comment sends the pull request to revise and it merges after': the task in Pull requests, then Done today.
89. `review.spec.js` 'a pull request that needs a person merges once approved from the task screen': the review in Needs you.
90. `refusals.spec.js` 'a gate that keeps failing stops the task, and the board shows what failed': the failure card in Needs you with "See what failed".
91. `refusals.spec.js` 'a project that is not set up says what it misses, starts nothing, and starts once it is set up': Not started "Plan" disabled, then enabled.
92. `refusals.spec.js` 'a task whose worktree has uncommitted work is only cancelled once the user discards it': located through Needs you.
93. `refusals.spec.js` 'a short name that is taken is refused in the new task dialog': the task in Not started / Done today.
94. `live-updates.spec.js` 'the board follows an agent and another client without a reload': Not started → Running → Needs you ("Build", "Review plan") without a reload.
95. `live-updates.spec.js` 'the board catches up when the network comes back': the task in Not started.
96. `live-updates.spec.js` 'the board replaces an event stream that went silent': the task in Not started.
97. `titles.spec.js` 'the board shows a task by the title the agent made': the row in Not started.
98. `titles.spec.js` 'editing a backlog task gives it a new title': the row in Not started.
99. `attachments.spec.js` 'images added with a task, an answer and feedback reach its agent and its page': Needs you "Answer 1 question", "Review plan".
100. `plan-viewer.spec.js` "a plan's table and diagrams are drawn, and a broken diagram shows its source": opened from Needs you "Review plan".
101. `usage-limit.spec.js` 'the factory waits for the usage limit and starts again when resumed': the task in Queue, then Running / Needs you.
