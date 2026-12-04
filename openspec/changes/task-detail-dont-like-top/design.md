# Design

## Review

- Decided (Q1): the time shown is the time spent in the current phase, not since the task was added, since work started, nor agent time.
- Phase entry is the latest history entry with `to` = the task's phase and `from` ≠ `to` (the `created` entry for the backlog), not `updated_at`, which moves on every event.
- Everything is derived in the board from the task detail it already reads: no server change, not a new `phase_entered_at` field.
- New functions: `phaseEnteredAt` (board/task-text.ts), `timeInPhase` (app/time.ts), component `PhaseSection` (in TaskAside.tsx). Removed: `PhaseBar`.
- HTTP API, CLI and stored files: none changed.
- Out of scope: the board's cards, the Logs tab, the top bar's "Waiting on you"/agent status (kept as is).
- Assumed: the "Phase" section goes first in the side, above the human's move; the label is a `pill` in the tone `statusOf` gives (human/agent/neutral).
- Assumed: the line reads "In this phase: <time>"; units are d/h/m with zero parts left out ("2d 3h"), and closed or cancelled tasks keep counting since they entered that phase.
- Assumed: refreshed by the existing `useNow` (every 30 s), not a new timer.
- Risk: a task whose history lacks the entry into its phase (old or hand-edited records) shows the label without the time.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/board/task-text.ts
/** When the task entered `phase`: the `at` of the latest history entry that
 * moved it there (from another phase), or of its `created` entry for the
 * backlog; undefined when the history does not say. */
export function phaseEnteredAt(history: readonly HistoryEntry[], phase: Phase): string | undefined;
```

```ts
// apps/desktop/src/app/time.ts
/** How long since `iso`, to the minute: "just now", "1m", "1h 5m", "2d 3h". */
export function timeInPhase(iso: string, now: Date): string;
```

```tsx
// apps/desktop/src/task/TaskAside.tsx
/** The task's phase as a label, and how long it has been in it. A
 * `<section aria-label="Phase">`, first in the side. */
function PhaseSection({ detail, readiness, queued }: { detail: TaskDetail; readiness: Readiness; queued: QueueEntry | null }): JSX.Element;
```

```tsx
// apps/desktop/src/task/TaskScreen.tsx
// removed: function PhaseBar({ task, readiness, queued }): JSX.Element;
```

```css
/* apps/desktop/src/App.css */
/* removed: .phasebar, .phasebar li…, .phasebar-note and their media-query rules */
/* added: .phase-label (the pill's size in the side) */
```

## Call Stack

Opening a task (and every refresh of `now` or the detail):

1. `TaskScreen({ slug, project })` → `useTaskDetail(app.project, slug)` → renders `TaskAside({ detail, readiness, queued, onDone })` (no `PhaseBar`).
2. `TaskAside` → `PhaseSection({ detail, readiness, queued })` first, then the move, "Task", "History".
3. `PhaseSection` → `useNow()` → `statusOf(task, readiness, now, queued).tone` → `phaseLabel(task.phase)` → `phaseEnteredAt(detail.history, task.phase)` → when defined, `timeInPhase(enteredAt, now)` → "In this phase: <time>".

## Test Plan

1. Through the entry point (component tests)
   - `apps/desktop/src/task/TaskScreen.test.tsx`
     - `it("should show the task and where it stands")` (replaces "…and its phases"): the title and "Waiting on you" are shown, and no "Phases" list.
   - `apps/desktop/src/task/TaskAside.test.tsx`
     - `it("should show the task's phase and how long it has been in it")`: opening add-due-dates, the "Phase" region reads ["Ready to build", "In this phase: 25m"].
     - `it("should count the time in the phase from when the task went back to it")`: after `theFake().feedback(…"add-due-dates"…)`, the "Phase" region reads ["Planning", "In this phase: just now"].
     - `it("should show the phase of a cancelled task")` (replaces TaskScreen's "should show a cancelled task off the phases"): opening remote-sync from the cancelled dialog, the "Phase" region reads ["Cancelled", "In this phase: 4d"] and there is no "Phases" list.
     - `it("should show the phase without the time if the history does not say when it entered it")`: `TaskAside` rendered with yarrtube's subtitle-language-picker detail shows "Publishing" and no "In this phase" line.
3. Below the entry point (logic tests)
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should find when the task entered its phase")`: the `at` of the latest entry with `to` = phase and `from` ≠ `to`, ignoring later same-phase entries (needs-human, answered).
     - `it("should find the latest entry if the task came back to its phase")`: planning → ready-to-build → planning gives the second entry into planning.
     - `it("should take the creation for a task in the backlog")`.
     - `it("should find nothing if no entry moved the task into its phase")`.
   - `apps/desktop/src/app/time.test.ts`
     - `it("should say just now for less than a minute in a phase")`: 0 and 0.5 min → "just now".
     - `it("should say the time in a phase in days, hours and minutes, leaving out zero parts")`: 1, 59, 60, 65, 24·60, 24·60+3·60, 2·24·60+3·60+5 min → ["1m", "59m", "1h", "1h 5m", "1d", "1d 3h", "2d 3h 5m"].
4. End to end
   - `e2e-tests/tests/happy-path.spec.js` (step added to "a task goes from the board to a published pull request and is closed"): on the published task's page, the "Phase" region shows "Published" and a line matching `In this phase: (just now|\d+m)`.
