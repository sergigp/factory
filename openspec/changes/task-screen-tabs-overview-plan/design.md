## Review

- Activity built in the app from `TaskDetail.history` + `TaskDetail.sessions`, not from `factory.timeline()`: the brief asks for it and it needs no second read; gate rounds and run failures stay in Logs.
- A session stands for the `agent started` it pairs with (main's pairing rule from `history-lines.ts`, kept), and for the `agent stalled`/`reported …` entries up to the next agent start; `needs-human` and moves stay entries, so a report's note is said once, by the move the factory copies it into, not on the session too.
- Failed = not at work, reported nothing, not stopped at the usage limit (main's `sessionRow` rule); groups only over adjacent items of the merged list, so any move between two failures splits them.
- Plan-gap "Your decision" moves into the Overview with the blocked "Your answer" (the brief puts the forms that stop a task there), not left in the side; the verdict stays in the side.
- The Overview says the status as a paragraph, not a heading: main (#45) made the side's box the one heading of the status; it has no "This page updates…" (the side says it).
- The Plan tab replaces main's "Change" section (#43), not both: the brief wants the plan at full width once, not stacked.
- "Open log" selects Logs and opens the existing log dialog over it; tab state is local (no router); arrows select as they move.
- New: `TaskTab`, `ActivityEntry`, `ActivityItem`, `ActivityDay`, `Actor`, `TaskTabs`, `ActivityList`, `QuestionsTab`; changed props: `TaskAside`, `ChecksPanel`, `PlanGapPanel`, `PlanViewer` (optional `chosen`/`onChoose`); removed: `Sessions`, `HistoryList`, `historyLines`, `sessionRow`. Storage, HTTP API, binary, dependencies: none.
- Out of scope: when a question was answered (not in `Question`), live agent output, the board. Assumed: Overview shows the latest 5 items, the side 3; a group's day is its newest session's; the fake gains one todo-cli task failed three times in a row (the queued state is `undo-last-command`).
- Risk: nested `tabpanel`s (the task's Plan panel holds the plan viewer's file panel), so e2e steps that read the plan with an unscoped `getByRole('tabpanel')` must scope to the "Plan" panel; tests waiting for "History" or the "Change" region change too.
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
  class PlanGapPanel:::changed
  class Sessions:::removed
  class HistoryList:::removed
  class PlanViewer:::changed
  class TaskDetail
  TaskScreen --> PlanViewer : chosen, onChoose
  TaskScreen --> TaskTabs : tabs, selected
  TaskScreen --> ActivityList : items
  TaskScreen --> QuestionsTab : questions
  TaskScreen --> ChecksPanel : blocked
  TaskScreen --> PlanGapPanel : plan-gap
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

/** The tabs the task has, in TASK_TABS order: Plan with plan files, Questions with questions, Activity with items. */
export function tabsOf(detail: TaskDetail, activity: readonly ActivityItem[]): TaskTab[];

/** The tab's name without count: "Overview", "Plan", "Questions", "Activity", "Logs" (its panel's name). */
export function tabName(tab: TaskTab): string;

/** The tab's label: its name, and for Questions "Questions · <n>" or "Questions · <k> open". */
export function tabLabel(tab: TaskTab, questions: readonly Question[]): string;

/** Plan when the need is "plan" and the tabs have it; Overview otherwise. */
export function openingTab(need: Need, tabs: readonly TaskTab[]): TaskTab;

/** The tab after the task was read again: the opening tab when the need changed to one that waits on
 * the human (`needWaitsOnYou`), Overview when `selected` is no longer in `tabs`, `selected` otherwise. */
export function tabAfterUpdate(selected: TaskTab, before: Need, after: Need, tabs: readonly TaskTab[]): TaskTab;
```

```ts
// apps/desktop/src/task/activity.ts  (replaces task/history-lines.ts)
export const NOTE_LIMIT = 140;

export type Actor = "you" | "agent" | "factory";

export type SessionEntry = {
  readonly kind: "session";
  readonly at: string;
  readonly session: AgentSession;
  /** The newest session, with no end, while an agent runs the task. */
  readonly running: boolean;
  readonly failed: boolean;
};

export type HistoryItem = {
  readonly kind: "history";
  readonly at: string;
  readonly actor: Actor;
  /** The sentence, its note without absolute paths or its "; its log is <path>" part, cut to NOTE_LIMIT and "…". */
  readonly sentence: string;
  /** The whole sentence when the note was cut; undefined otherwise. */
  readonly full: string | undefined;
  /** The log the note names, by its last path segment; undefined otherwise. */
  readonly log: string | undefined;
};

export type ActivityEntry = HistoryItem | SessionEntry;

export type FailedGroup = {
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

export type ActivityItem = ActivityEntry | FailedGroup;

export interface ActivityDay {
  readonly heading: string;
  readonly items: readonly ActivityItem[];
}

/** History and sessions merged newest first, each session standing for the agent events of its run. */
export function activityOf(history: readonly HistoryEntry[], sessions: readonly AgentSession[], agentRunning: boolean): ActivityEntry[];

/** Two or more adjacent failed sessions of one phase and ending become one failed-group. */
export function groupFailures(entries: readonly ActivityEntry[]): ActivityItem[];

/** `activityOf` then `groupFailures`. */
export function activityItems(detail: TaskDetail): ActivityItem[];

/** The items under their day's heading, in order. */
export function byDay(items: readonly ActivityItem[], now: Date): ActivityDay[];

/** "running for 5 min", "reported done", "stopped at the Claude usage limit", "exited with status 1",
 * "ended without reporting an outcome", "no end recorded". */
export function sessionEnding(session: AgentSession, running: boolean, now: Date): string;

/** The full text: "Building agent · 1m 15s · exited with status 1", "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1", a history item's sentence. */
export function itemText(item: ActivityItem, now: Date): string;

/** The side's text: "Building agent · exited with status 1", "3 failed attempts in Building", a history item's sentence. */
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
// apps/desktop/src/board/task-text.ts  (sessionRow and SessionRow removed)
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
/** The items under their day headings, groups collapsed, notes cut behind "more";
 * `limit` keeps the newest that many. */
export function ActivityList(props: { items: readonly ActivityItem[]; limit?: number; onOpenLog(log: string): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/QuestionsTab.tsx
export function QuestionsTab(props: { questions: readonly Question[] }): JSX.Element;
```

```tsx
// apps/desktop/src/task/ChecksPanel.tsx  (Sessions removed; "Your answer" moved here from TaskAside)
export function ChecksPanel(props: { task: Task; onDone(): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/PlanGapPanel.tsx  (sessions removed; "Your decision" moved here from TaskAside)
export function PlanGapPanel(props: { task: Task; onDone(): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/PlanViewer.tsx  (the chosen file may be held by the caller; without `chosen`, it holds it itself as today)
export function PlanViewer(props: { task: Task; files: PlanFile[]; chosen?: string; onChoose?(path: string): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/TaskAside.tsx  (History, Comment and the plan-gap box removed; Activity section added)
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
// todo-cli gains `import-from-csv`: building, blocked "building stopped after 3 failed runs", three building sessions
// that each exited with status 1 after ~60 s, each with its `agent started` and an `agent stalled` whose note ends
// "; its log is /home/me/.factory/…/<log>", then `needs-human` with a note holding an absolute path.
// Removed with their callers: apps/desktop/src/task/HistoryList.tsx, apps/desktop/src/task/history-lines.ts (+ test).
```

## Call Stack

Opening and updating:
1. `TaskScreen({ slug, project })` → `useTaskDetail` → `detail`; `need = needOf(task, readiness, queued)`; `activity = activityItems(detail)` → `activityOf(history, sessions, task.agent_running)` → `groupFailures(entries)`.
2. `tabs = tabsOf(detail, activity)`; first load: `selected = openingTab(need, tabs)`.
3. Each later read: `selected = tabAfterUpdate(selected, previousNeed, need, tabs)`; state holds `{ tab, need }`, adjusted during render when `need` or `tabs` changed.
4. `TaskTabs({ tabs, selected, label: (tab) => tabLabel(tab, detail.questions), onSelect })` → `div role="tabpanel" id=tabIds(tab).panel aria-label=tabName(tab)` for the selected tab only.
5. Panel by tab: overview → `OverviewTab` (private in `TaskScreen.tsx`, keyed by `${slug}-${need}`) → by need `QuestionsPanel` | `FindingsPanel` | `PlanGapPanel({ task, onDone })` | `ChecksPanel({ task, onDone })` | `<p>{statusOf(task, readiness, now, queued).text}</p>` + `ActivityList({ items: activity, limit: 5, onOpenLog })` + `FindingsTable`; plan → `PlanViewer({ task, files, chosen: planFile, onChoose: setPlanFile })` (`planFile` is `TaskScreen` state, so the file chosen survives leaving the Plan tab and need changes); questions → `QuestionsTab({ questions })`; activity → `ActivityList({ items: activity, onOpenLog })`; logs → `LogsTab({ task })`.
6. `TaskAside({ …, activity, onSeeActivity: () => select("activity") })` → section "Activity" below `UsageSection`: `activity.slice(0, 3)` as `clock(at, now)` + `shortText(item, now)`, then "See all activity".

Open log: `ActivityList` "Open log" (a session's `session.log`, or a history item's `log`) → `onOpenLog(log)` → `TaskScreen` selects "logs" → `app.show({ name: "log", slug, log })`.

Keyboard: `TaskTabs` `onKeyDown` ArrowRight/ArrowLeft (wrapping), Home, End → `onSelect(next)` → focus moves to `tabIds(next).tab`.

Answer a blocked task: `ChecksPanel` "Answer and resume <phase>" → `app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment }, images))` → notice → `onDone()`.

Decide a plan gap: `PlanGapPanel` → `PlanGapDecision({ slug, onDone })` (unchanged component, moved from `TaskAside`).

## Test Plan

1. Through the entry point (component tests)

`apps/desktop/src/task/TaskScreen.test.tsx`, on the fake factory:
- `it('should open on the overview with the questions of a task waiting on you')`: config-file-support: tabs Overview, Questions · 3 open, Activity, Logs; Overview selected with the questions panel.
- `it('should open on the plan of a task waiting for approval')`: add-due-dates: Plan selected with the plan files and the verdict beside it; tabs Overview, Plan, Questions · 1, Activity, Logs.
- `it('should show only the tabs a task has')`: a backlog task: Overview, Activity, Logs.
- `it('should show where a task stands while an agent works on it')` (rewritten): the Overview's paragraph "Agent is building · …", its latest activity; no plan files and no questions in the Overview.
- `it('should not head the overview with the status line')` (kept): no level-1 "Agent is building".
- `it('should show where a task stands once closed')`: Overview sentence starts with "Closed", latest activity starts with "You closed the task.".
- `it('should show the findings of a task verified')` (kept): the findings table in the Overview.
- `it('should show the plan of a task at work in its tab')`: replaces the three "should show the change below …" tests and "should say a backlog task has no plan files yet": Plan tab on a building task shows its plan files; no "Change" region anywhere.
- `it('should keep the plan file chosen when the task's need changes')` (rewritten from "should keep the file chosen…"): `tasks.md` chosen in Plan, the task stops for questions → Overview selected; Plan again shows `tasks.md`.
- `it('should list every question with its answer')`: Questions tab rows: Q1 with "In ~/.config/todo/, following XDG.", Q2–Q4 "Not answered yet".
- `it('should list the activity of a task by day')`: Activity tab of a seeded task: day headings and entries with their times, a session as one entry, labels "You", "Agent", "Factory".
- `it('should show failed attempts in a row as one group')`: import-from-csv: one collapsed danger entry "3 failed attempts in Building · … · exited with status 1"; no absolute path anywhere in the panel.
- `it('should expand a group of failed attempts')`: expanding lists the three session entries.
- `it('should say the reason of a plan gap once in the activity')` (from TaskAside's "…once in the history"): the move keeps the reason, the verification session reads "reported a gap in the plan", the reason is in the panel once.
- `it('should cut a long note in the activity behind more')` (from TaskAside's "…in the history behind more"): 140 characters and "…", "more", whole and "less", cut again.
- `it('should open a session log in the logs tab')`: "Open log" selects Logs and shows the "Agent session" dialog with that log name.
- `it('should open the log a note names')`: import-from-csv's `needs-human` entry: "Open log" opens the dialog on the path's last segment; the sentence has no "its log is".
- `it('should open all the activity from the side')`: "See all activity" selects the Activity tab.
- `it('should keep the selected tab while the task updates')`: Activity selected on a task at work; the fake changes the task; Activity still selected.
- `it('should select the plan when the plan is written')`: Logs selected on a planning task; the fake moves it to ready-to-build; Plan selected.
- `it('should select the overview when the task starts waiting on you')`: Activity selected; the fake stops the task with open questions; Overview selected with the questions panel.
- `it('should move between tabs with the arrow keys')`: Right, Left, End, Home move focus and selection, wrapping; only the selected tab has tabindex 0; the panel is named by its tab's name.
- `it('should answer a blocked task from the overview')`: shell-completions: Overview shows the checks panel and "Your answer"; sending posts `{ questions: {}, findings: {}, comment }`, the board shows "Answer sent. An agent resumed building.".
- Moved unchanged from `TaskAside.test.tsx` (the forms leave the side): `it('should answer a blocked task with the images picked')`, `it('should keep the comment and the images if an image is refused')`, `it('should fail to answer a blocked task if the factory refuses')`, `it('should send the decision on a plan gap to the planner')`, `it('should fail to send a decision on a plan gap if none is written')`; `it('should answer a blocked task with a comment and resume its phase')` is superseded by "should answer a blocked task from the overview".
- `it('should show a plan gap as the question to decide')` (kept): the plan-gap panel, now with "Your decision" under it and no "Agent sessions".
- `it('should switch between the task and its logs')`: removed (superseded by the tab tests).

`apps/desktop/src/task/TaskAside.test.tsx`:
- `it("should show the task's details and its latest activity")` (rewritten from "…its history, the latest first"): the side's "Activity" lists the 3 newest in short form; no "History" heading.
- `it('should date an activity entry from another day')` (rewritten from "should date a history entry…"): "3 Dec 14:50".
- `it('should not offer the answer to a blocked task or the decision on a plan gap beside it')`: the side of shell-completions has no "Your answer", that of a plan-gap task no "Your decision".
- `it('should show the usage of each phase above the activity, with a total')` (renamed from "…above the history…").
- `it('should open the log of the session an agent started from the history')`: removed (the session entry's "Open log" covers it).
- `it('should edit the description of a backlog task')` (kept): asserts the side's latest activity entry "You edited the description.".

`apps/desktop/src/task/ChecksPanel.test.tsx`: the four `Sessions` tests are removed with the component.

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

`apps/desktop/src/task/activity.test.ts` (history-lines.test.ts's tests fold in here):
- `it('should merge history and sessions newest first')`
- `it('should pair a session with the agent events of its run')`: `agent started`, `agent stalled` and `reported done` absorbed; one session entry.
- `it('should pair sessions of the same second in order')`
- `it('should keep an agent event that has no session')`
- `it('should keep the reason the task stopped as its own entry')`: `needs-human` after a session is a factory entry.
- `it('should say how a session ended')`: running, each report, usage limit, exit status, killed, timed out, "the agent ended", no end recorded.
- `it('should mark a session failed if it is over and reported nothing')`: and not a usage-limit stop.
- `it('should group consecutive failures of the same phase and ending')`: three exits with status 1 → one group with from, to and its sessions.
- `it('should not group failures with a different ending')`
- `it('should not group failures of a different phase')`
- `it('should not group failures with another entry between them')`
- `it('should not group a single failure')`
- `it('should say who acted')`: you, agent, factory, unknown event → factory.
- `it('should write the full and short text of each item')`
- `it('should drop absolute paths from notes')`
- `it('should take the log a note names out of its sentence')`
- `it('should cut a note longer than 140 characters')`
- `it('should keep a note of 140 characters whole')`
- `it('should split the items by day')`

`apps/desktop/src/app/time.test.ts`:
- `it('should head a day as today, yesterday or its date')`
- `it('should head a day of an earlier year with its year')`

`apps/desktop/src/board/task-text.test.ts`: `sessionRow`'s tests removed with it.

4. End to end (`e2e-tests/tests/`)

- `happy-path.spec.js` — `test('a task goes from the board to a published pull request and is closed')` (steps changed): the plan is read in `getByRole('tabpanel', { name: 'Plan' })`; on the published task's screen, the side's "Activity" lists "Moved to Published."; "See all activity" selects the Activity tab, which lists "You approved the plan.", "Task added to the backlog." and a "Planning agent ·" entry under "Today"; the "Questions · 1" tab lists "Where should due dates be stored?" with "In a table of their own"; "Open log" on the planning entry selects Logs and shows the "Agent session" dialog.
- `findings.spec.js` — `test('a finding decided as "fix" is fixed and the task is published')` (step changed): "The task's change stays in view" becomes the Plan tab listing `proposal.md` beside the Overview's findings panel. `test('a finding decided as "change the plan" sends the task back to planning')` (steps changed): the decision is written in the Overview; the Activity tab shows the reason once and a "Verification agent ·" entry whose "Open log" opens the `-verification` log; the plan is read in the "Plan" panel.
- `build-progress.spec.js` — `test(…)` (step changed): the Plan tab's file tabs read `proposal.md`, `design.md`, `tasks.md · 1/3`, instead of the "Change" region's.
- `titles.spec.js` — `test('the board shows a task by the title the agent made')` (step changed): the side's "Activity" heading instead of "History".
- `attachments.spec.js`, `live-updates.spec.js`, `refusals.spec.js`, `plan-viewer.spec.js` (steps changed): `page.getByRole('tabpanel')` reading the plan becomes `page.getByRole('tabpanel', { name: 'Plan' })`; live-updates thereby asserts the Plan tab is selected by itself when the plan is written.
