## Review

- A Running card opens its task wherever it is clicked, loses "Open task", and shows build progress as a bar with "<done>/<total> tasks": a card building with plan progress 5 of 10 shows a half-filled bar and "5/10 tasks", and a click on its live tail opens the task screen.
- Whole-card click is an `onClick` on the card's `<article>` that ignores clicks from inside a button, link, field or dialog and clicks ending a text selection, not a CSS overlay stretched from the title button: an overlay cannot open a task whose title is still being named, blocks selecting the live tail, and jsdom cannot test it.
- The title button stays the keyboard and screen-reader way in; the card's own click is a mouse convenience, so no new focusable element.
- The text counts done tasks ("5/10 tasks", the bar at 50%), not "plan task 6 of 10": a bar and a count both read as work finished.
- The task screen's "Agent running" card keeps "plan task <i> of <n>" (`runningProgress` stays for it).
- New public types: `ProgressBar` (ui primitive); functions `buildProgress`, `buildProgressText`. Storage, schema, server and API: none.
- Out of scope: progress for planning, verification and publishing (Q1 answered "a"), a phase stepper, server changes.
- Assumed: done count, not done + 1; clicks inside the live tail open the task; while a title is being named the card still opens the task.
- Risk: React portals bubble clicks from an opened image dialog to the card; the dialog exclusion covers it and has its own test.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/board/running-progress.ts
/** The plan progress while building with a known one; undefined otherwise. */
export function buildProgress(task: Task): PlanProgress | undefined;
/** "<done>/<total> tasks". */
export function buildProgressText(progress: PlanProgress): string;
// runningProgress(task) unchanged, still used by the task screen.
```

```tsx
// apps/desktop/src/ui/ProgressBar.tsx
/** A thin bar filled to value / max: role "progressbar" named by `label`, with aria-valuenow, -valuemin 0 and -valuemax. */
export function ProgressBar({ value, max, label }: { value: number; max: number; label: string });
```

```tsx
// apps/desktop/src/board/RunningSection.tsx
// RunningCard: <article onClick={…}>; head shows <ProgressBar label="Plan progress"> + buildProgressText when buildProgress(task), else runningProgress(task); "Open task" TextLink removed.
/** Whether a click on the card opens the task: not from inside a button, link, field or dialog, and not ending a text selection. */
function opensTask(event: MouseEvent<HTMLElement>): boolean;
```

```css
/* apps/desktop/src/App.css */
/* .running-card: cursor pointer; .running-card:hover .card-title underlined; .progress-bar track + fill in tokens only (fill var(--phase-building-text)). */
```

## Call Stack

- Click on a Running card: `RunningCard` article `onClick(event)` → `opensTask(event)` → (true) `app.go({ name: "task", slug })`. A click on the title button: the button's own `app.go` runs, and `opensTask` returns false for it (inside a button), so the task opens once.
- Render of the head: `RunningCard` → `buildProgress(task)` → defined: `ProgressBar({ value: done, max: total, label: "Plan progress" })` + `buildProgressText(progress)`; undefined: `runningProgress(task)` ("round N").

## Test Plan

### 1. Through the entry point (component tests, `apps/desktop/src/board/RunningSection.test.tsx`)

Behaviour: a building card shows its progress as a bar and a task count
- `it('should show a running task\'s progress, time and title')` (updated): plan progress 5 of 10 → progressbar "Plan progress" with aria-valuenow 5, aria-valuemax 10; text "5/10 tasks"; no "plan task" text; "agent running", "21 m", title button.
- `it('should show an empty bar before the first plan task is done')`: 0 of 4 → aria-valuenow 0, "0/4 tasks".
- `it('should show the round of a task without plan progress')` (updated): planning, 0 failed gates → "round 1", no progressbar.
- `it('should show the round of a building task without plan progress')`: building, plan progress undefined, 2 failed gates → "round 3", no progressbar.

Behaviour: the whole card opens the task
- `it('should open the task from anywhere on its card')`: clicks on "5/10 tasks", on a live tail line and on the title → `asked.routes` is the task route once per click (three entries, no duplicates).
- `it('should open the task from its card while the title is being named')`: `title_pending` true, title undefined → click on "Naming the task…" opens the task.
- `it('should not show an open task link')`: no button named "Open task" in the card.
- `it('should open the full log')` (updated): `asked.dialogs` is the log dialog and `asked.routes` is `[]`.
- `it('should skip opening the task if the click ends a text selection')`: select a live tail line's text (Selection API), click it → `asked.routes` is `[]`.
- `it('should skip opening the task from an opened image')`: task with one attachment; click its thumbnail, then the image inside the dialog → the dialog is open and `asked.routes` is `[]`.

### 3. Below the entry point (logic tests, `apps/desktop/src/board/running-progress.test.ts`)

Support the first behaviour of group 1.
- `it('should give the plan progress only while building')`: building with 5/10 → `{ done: 5, total: 10 }`; building without progress, verification with progress, planning → `undefined`.
- `it('should write the task count')`: `{ done: 0, total: 4 }`, `{ done: 5, total: 10 }`, `{ done: 10, total: 10 }` → "0/4 tasks", "5/10 tasks", "10/10 tasks".
- Existing `runningProgress` tests stay as they are.

### 4. End to end (`e2e-tests/tests/build-progress.spec.js`)

- `the board and the task follow a build as it ticks its tasks` (updated step): the Running card reads "1/3 tasks" and has a "Plan progress" progressbar; the task is opened by clicking the card's "1/3 tasks" text instead of its title, and the Documents nav shows as before; after release no text matching `/^\d+\/\d+ tasks$/` remains.
