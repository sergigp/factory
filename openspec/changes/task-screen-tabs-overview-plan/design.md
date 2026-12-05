## Review

- Activity built in the app from `TaskDetail.history` + `TaskDetail.sessions`, not from `factory.timeline()`: the brief asks for it, and it needs no second read; gate rounds and run failures stay in Logs.
- A session absorbs `agent started`, `agent stalled`, `reported done|plan-gap|needs-human` of its phase between its start and the next session's start; `needs-human` stays its own factory entry, because its note is the reason the task stopped.
- Failed = session over and reported nothing (usage-limit endings included); grouping is over consecutive items of the merged list, so any move between two failures splits them.
- "Open log" selects the Logs tab and opens the existing log dialog over it, not a new per-session view in Logs (Logs stays as it is).
- The blocked-task answer form moves from the side into the Overview, under the checks panel, as the brief places forms there; the verdict stays in the side.
- The Overview of a task with no form keeps the findings table under its latest 5 entries: no other tab shows settled findings.
- Tab state is local state, not the URL: the app has no router (`Route` in `app-context.ts`).
- Arrow keys select as they move (automatic activation), not focus-then-Enter.
- New types: `TaskTab`, `ActivityEntry`, `ActivityItem`, `ActivityDay`, `Actor`; changed props: `TaskAside`, `ChecksPanel`. `Sessions` removed.
- Storage, HTTP API, binary: none. No new dependency.
- Out of scope: when a question was answered (not in `Question`), live agent output, the board.
- Assumptions: Overview shows 5 latest items, the side 3; a group's day heading is its newest session's day; sample data gains two yarrtube tasks (queued, failed three times) for the evidence.
- Only the selected tab's panel is rendered, so the e2e suite's `getByRole('tabpanel')` stays unambiguous.
- Risk: tests waiting for the "History" heading (`render-app.tsx`, `TaskScreen`, `CancelDialog`, `App.notifications`, e2e `titles.spec.js`) or reading old entries from the side (e2e `happy-path.spec.js`) must use the side's "Activity" heading or the Activity tab.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Task screen types after the change
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class TaskScreen:::changed
  class TaskTabs:::new
  class TaskTab:::new
  class ActivityList:::new
  class ActivityItem:::new
  class ActivityEntry:::new
  class ActivityDay:::new
  class QuestionsTab:::new
  class TaskAside:::changed
  class ChecksPanel:::changed
  class Sessions:::removed
  class TaskDetail
  TaskScreen --> TaskTabs : tabs, selected
  TaskScreen --> ActivityList : items
  TaskScreen --> QuestionsTab : questions
  TaskScreen --> ChecksPanel : blocked
  TaskScreen --> TaskAside : activity, onSeeActivity
  TaskTabs --> TaskTab
  ActivityItem <|-- ActivityEntry
  ActivityList --> ActivityDay
  ActivityDay o-- ActivityItem
  TaskDetail ..> ActivityEntry : history + sessions
```

## Types & Signatures

```ts
// apps/desktop/src/task/task-tabs.ts
export const TASK_TABS = ["overview", "plan", "questions", "activity", "logs"] as const;

export type TaskTab = (typeof TASK_TABS)[number];

/** The tabs the task has, in TASK_TABS order: Plan with plan files, Questions with questions, Activity with entries. */
export function tabsOf(detail: TaskDetail, activity: readonly ActivityItem[]): TaskTab[];

/** "Overview", "Plan", "Questions · <n>" or "Questions · <k> open", "Activity", "Logs". */
export function tabLabel(tab: TaskTab, questions: readonly Question[]): string;

/** Plan when the need is "plan" and the tabs have it; Overview otherwise. */
export function openingTab(need: Need, tabs: readonly TaskTab[]): TaskTab;

/** The tab after the task was read again: the opening tab when the need changed to one that waits on the human,
 * Overview when `selected` is no longer in `tabs`, `selected` otherwise. */
export function tabAfterUpdate(selected: TaskTab, before: Need, after: Need, tabs: readonly TaskTab[]): TaskTab;
```

```ts
// apps/desktop/src/task/activity.ts
export type Actor = "you" | "agent" | "factory";

export type SessionEntry = {
  readonly kind: "session";
  readonly at: string;
  readonly session: AgentSession;
  /** The session at work: the newest, with no end, while an agent runs the task. */
  readonly running: boolean;
  readonly failed: boolean;
};

export type ActivityEntry =
  | { readonly kind: "move"; readonly at: string; readonly actor: Exclude<Actor, "agent">; readonly text: string }
  | SessionEntry;

export type ActivityItem =
  | ActivityEntry
  | {
      readonly kind: "failed-group";
      /** The newest session's start: where the group sits in the list. */
      readonly at: string;
      readonly phase: Phase;
      /** How they ended, as `sessionEnding` says it. */
      readonly ending: string;
      readonly from: string;
      readonly to: string;
      /** Newest first. */
      readonly sessions: readonly SessionEntry[];
    };

export interface ActivityDay {
  readonly heading: string;
  readonly items: readonly ActivityItem[];
}

/** History and sessions merged newest first, each session standing for the agent events of its run. */
export function activityOf(history: readonly HistoryEntry[], sessions: readonly AgentSession[], agentRunning: boolean): ActivityEntry[];

/** Two or more consecutive failed sessions of one phase and ending become one failed-group. */
export function groupFailures(entries: readonly ActivityEntry[]): ActivityItem[];

/** `activityOf` then `groupFailures`. */
export function activityItems(detail: TaskDetail): ActivityItem[];

/** The items under their day's heading, in order. */
export function byDay(items: readonly ActivityItem[], now: Date): ActivityDay[];

/** "running for 5 min", "reported done", "exited with status 1", "ended without reporting", "no end recorded". */
export function sessionEnding(session: AgentSession, running: boolean, now: Date): string;

/** The full text: "Building agent · 1m 15s · exited with status 1", "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1", a move's sentence. */
export function itemText(item: ActivityItem, now: Date): string;

/** The side's text: "Building agent · exited with status 1", "3 failed attempts in Building", a move's sentence. */
export function shortText(item: ActivityItem, now: Date): string;

export function actorOf(item: ActivityItem): Actor;

/** Whether the item is shown in the danger colour. */
export function isFailed(item: ActivityItem): boolean;

/** Each absolute path in `text` as its last segment. */
export function withoutAbsolutePaths(text: string): string;
```

```ts
// apps/desktop/src/app/time.ts
/** "Today", "Yesterday", "3 Dec", "28 Nov 2025", by local day. */
export function dayHeading(iso: string, now: Date): string;

/** "15:31", 24-hour, en-GB. */
export function timeOfDay(iso: string): string;
```

```ts
// apps/desktop/src/board/task-text.ts
/** The chosen option's text, the answer as written, or undefined while open. */
export function answerText(question: Question): string | undefined;
```

```tsx
// apps/desktop/src/task/TaskTabs.tsx
/** The tab's and its panel's element ids. */
export function tabIds(tab: TaskTab): { tab: string; panel: string };

/** The task's views as an ARIA tab list "Task views": arrows, Home and End select. */
export function TaskTabs(props: { tabs: readonly TaskTab[]; selected: TaskTab; label(tab: TaskTab): string; onSelect(tab: TaskTab): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/ActivityList.tsx
/** The items under their day headings, groups collapsed; `limit` keeps the newest that many. */
export function ActivityList(props: { items: readonly ActivityItem[]; limit?: number; onOpenLog(log: string): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/QuestionsTab.tsx
export function QuestionsTab(props: { questions: readonly Question[] }): JSX.Element;
```

```tsx
// apps/desktop/src/task/ChecksPanel.tsx  (Sessions removed; the answer form moved here from TaskAside)
export function ChecksPanel(props: { task: Task; onDone(): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/TaskAside.tsx  (History and Comment removed; Activity section added)
export function TaskAside(props: {
  detail: TaskDetail;
  readiness: Readiness;
  queued?: QueueEntry | null;
  activity: readonly ActivityItem[];
  onSeeActivity(): void;
  onDone(): void;
}): JSX.Element;
```

```ts
// apps/desktop/src/api/fake-seed.ts  (sample data only)
// yarrtube gains: a building task waiting in the queue for an agent, and a building task blocked after three
// sessions that each exited with status 1, with `agent started` / `agent stalled` history whose notes hold absolute log paths.
```

## Call Stack

Opening and updating:
1. `TaskScreen({ slug, project })` → `useTaskDetail` → `detail`; `need = needOf(task, readiness, queued)`; `activity = activityItems(detail)` → `activityOf(history, sessions, task.agent_running)` → `groupFailures(entries)`.
2. `tabs = tabsOf(detail, activity)`; first load: `selected = openingTab(need, tabs)`.
3. Each later read: `selected = tabAfterUpdate(selected, previousNeed, need, tabs)`; state holds `{ tab, need }`, adjusted during render when `need` or `tabs` changed.
4. `TaskTabs({ tabs, selected, label: (tab) => tabLabel(tab, detail.questions), onSelect })` → panel `div role="tabpanel" id=tabIds(tab).panel aria-labelledby=tabIds(tab).tab`.
5. Panel by tab: overview → `OverviewTab` (private in `TaskScreen.tsx`, keyed by `${slug}-${need}`) → by need `QuestionsPanel` | `FindingsPanel` | `ChecksPanel({ task, onDone })` | status heading + `ActivityList({ items: activity, limit: 5, onOpenLog })` + `FindingsTable`; plan → `PlanViewer({ task, files })`; questions → `QuestionsTab({ questions })`; activity → `ActivityList({ items: activity, onOpenLog })`; logs → `LogsTab({ task })`.
6. `TaskAside({ …, activity, onSeeActivity: () => select("activity") })` → section "Activity": `activity.slice(0, 3)` as `clock(at, now)` + `shortText(item, now)`, then "See all activity".

Open log: `ActivityList` "Open log" → `onOpenLog(session.log)` → `TaskScreen` selects "logs" → `app.show({ name: "log", slug, log })`.

Keyboard: `TaskTabs` `onKeyDown` ArrowRight/ArrowLeft (wrapping), Home, End → `onSelect(next)` → focus moves to `tabIds(next).tab`.

Answer a blocked task: `ChecksPanel` "Answer and resume <phase>" → `app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment }))` → `onDone()`.

## Test Plan

1. Through the entry point (component tests)

`apps/desktop/src/task/TaskScreen.test.tsx`, on the fake factory:
- `it('should open on the overview with the questions of a task waiting on you')`: config-file-support: tabs Overview, Questions · 3 open, Activity, Logs; Overview selected with the questions panel.
- `it('should open on the plan of a task waiting for approval')`: add-due-dates: Plan selected with the plan files and the verdict beside it; tabs Overview, Plan, Questions · 1, Activity, Logs.
- `it('should show only the tabs a task has')`: a backlog task: Overview, Activity, Logs.
- `it('should show where a task stands while an agent works on it')` (rewritten): heading "Agent is building", the update line, the latest activity; no plan files and no questions in the Overview.
- `it('should show where a task stands once closed')`: Overview heading "Closed", latest activity starts with "You closed the task.".
- `it('should show the findings of a task verified')` (kept): the findings table in the Overview.
- `it('should list every question with its answer')`: Questions tab rows: Q1 with "In ~/.config/todo/, following XDG.", Q2–Q4 "Not answered yet".
- `it('should list the activity of a task by day')`: Activity tab of a seeded task: day headings and entries with their times, a session as one entry.
- `it('should show failed attempts in a row as one group')`: the failed-three-times sample: one collapsed danger entry "3 failed attempts in Building · … · exited with status 1"; no absolute path anywhere in the panel.
- `it('should expand a group of failed attempts')`: expanding lists the three session entries.
- `it('should open a session log in the logs tab')`: "Open log" selects Logs and shows the "Agent session" dialog with that log name.
- `it('should open all the activity from the side')`: "See all activity" selects the Activity tab.
- `it('should keep the selected tab while the task updates')`: Activity selected on a task at work; the fake changes the task; Activity still selected.
- `it('should select the plan when the plan is written')`: Logs selected on a planning task; the fake moves it to ready-to-build; Plan selected.
- `it('should select the overview when the task starts waiting on you')`: Activity selected; the fake stops the task with open questions; Overview selected with the questions panel.
- `it('should move between tabs with the arrow keys')`: Right, Left, End, Home move focus and selection, wrapping; only the selected tab has tabindex 0; the panel is named by its tab.
- `it('should answer a blocked task from the overview')`: shell-completions: Overview shows the checks panel and "Your answer"; sending posts `{ questions: {}, findings: {}, comment }`, the board shows "Answer sent. An agent resumed building.".
- `it('should switch between the task and its logs')`: removed (superseded by the tab tests).

`apps/desktop/src/task/TaskAside.test.tsx`:
- `it('should show the latest activity beside the task')`: a task with 5 entries: the side's "Activity" lists the 3 newest in short form; no "History" heading.
- `it('should not offer the answer to a blocked task beside it')`: the side of a blocked task has no "Your answer".

`apps/desktop/src/task/ChecksPanel.test.tsx`: the `Sessions` tests are removed with the component.

3. Below the entry point (logic tests)

`apps/desktop/src/task/task-tabs.test.ts`:
- `it('should list only the tabs a task has')`
- `it('should label the questions tab with its count')`
- `it('should label the questions tab with the open count if some are open')`
- `it('should open on the plan if the plan waits for approval')`
- `it('should open on the overview if anything else waits on you')`
- `it('should open on the overview if nothing waits on you')`
- `it('should keep the selected tab if the need does not change')`
- `it('should keep the selected tab if the task stops waiting on you')`
- `it('should select the opening tab if the task starts waiting on you')`
- `it('should fall back to the overview if the selected tab is gone')`

`apps/desktop/src/task/activity.test.ts`:
- `it('should merge history and sessions newest first')`
- `it('should pair a session with the agent events of its run')`: `agent started` and `agent stalled` within its run are absorbed; one session entry.
- `it('should keep an agent event that has no session')`
- `it('should keep the reason the task stopped as its own entry')`: `needs-human` after a session is a factory entry.
- `it('should say how a session ended')`: running, each report, exit status, killed, timed out, "the agent ended", no end recorded.
- `it('should mark a session failed if it is over and reported nothing')`
- `it('should group consecutive failures of the same phase and ending')`: three exits with status 1 → one group with from, to and its sessions.
- `it('should not group failures with a different ending')`
- `it('should not group failures of a different phase')`
- `it('should not group failures with another entry between them')`
- `it('should not group a single failure')`
- `it('should say who acted')`: you, agent, factory, unknown event → factory.
- `it('should write the full and short text of each item')`
- `it('should drop absolute paths from notes')`
- `it('should split the items by day')`

`apps/desktop/src/app/time.test.ts`:
- `it('should head a day as today, yesterday or its date')`
- `it('should head a day of an earlier year with its year')`

4. End to end (`e2e-tests/tests/`)

- `happy-path.spec.js` — `test('a task goes from the board to a published pull request and is closed')` (steps changed): on the published task's screen, the side's "Activity" section lists "Moved to Published."; "See all activity" selects the Activity tab, which lists "You approved the plan.", "Task added to the backlog." and a "Planning agent ·" entry under "Today"; the "Questions · 1" tab lists "Where should due dates be stored?" with "In a table of their own"; "Open log" on the planning entry selects Logs and shows the "Agent session" dialog.
- `titles.spec.js` — `test('the board shows a task by the title the agent made')` (step changed): the task screen shows the side's "Activity" heading instead of "History".
