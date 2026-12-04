# Design

## Review

- Every derivation goes to a pure function (`task-text.ts`, new `task/plan-files.ts`), not inline in JSX; components only render them.
- The status leaves the top bar and the overview heading, and the side gets a box for a running agent and a usage-limit wait too, not only queued/paused: otherwise a running task would say its state nowhere but the chip.
- Failed session = reported nothing and not a usage-limit stop; the reason is `ended` without "the agent ", parsed from the server's words, not a new field (the brief forbids API changes).
- Log link = basename of the path after "; its log is " in a history note, the same name sessions use for their log; history in the Logs tab is unchanged.
- History dates: `clock()` already says "3 Dec 14:50"; the fix is the 52px time column that cut it.
- Backlog cards keep "Added <ago>" (their only time); closed/cancelled keep their date.
- New public functions: `moveTone`, `slugAndBranch`, `nextWaiting`, `sessionRow`, `historyLine`, `listedPlanFiles`, `openingPlanFile`; types `SessionRow`, `HistoryLine`. Changed: `taskHeading`, `statusOf` (queued tone).
- HTTP API, CLI, stored files: none. Sample data (`fake-seed.ts`) gains a stalled-agent history note and a `.openspec.yaml` plan file for the browser checks.
- Out of scope: new tabs, column changes, history structure, the Logs tab's wording.
- Risk: the failed/usage-limit split and the log link match the server's English sentences; a reworded server message falls back to "Failed: <whole ended text>" and a plain sentence with no link.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures

```ts
// apps/desktop/src/board/task-text.ts
/** What a task is called on screen: its title, or its description while it
 * has none, with trailing whitespace, ",", ":" and ";" trimmed. */
export function taskHeading(task: Task): string;

/** Where the task stands; a queued task is now in the "neutral" tone. */
export function statusOf(task: Task, readiness: Readiness, now: Date, queued?: QueueEntry | null): { text: string; tone: Tone };

/** "Agent is planning|building|verifying|opening the pull request", by phase. */
export function agentStatus(task: Task): string;

/** The tone of the side's box: "human" when the move is the human's
 * (start, plan, blocked, questions, findings, not-ready, agent-idle, merge),
 * "agent" for an agent at work, "neutral" otherwise (queued, paused, limited, nothing). */
export function moveTone(need: Need): Tone;

/** "<slug>", followed by " · branch <branch>" only when the branch is named otherwise. */
export function slugAndBranch(slug: string, branch: string | null): string;

/** The task "Next waiting" opens from `slug`: the next waiting one after it,
 * wrapping to the first; undefined when no other task waits. */
export function nextWaiting(waiting: readonly Task[], slug: string): Task | undefined;

/** A row of "Agent sessions": "<Phase> · running|<outcome>|stopped at the
 * Claude usage limit|Failed: <reason>", and whether it failed. */
export interface SessionRow {
  readonly text: string;
  readonly failed: boolean;
}
export function sessionRow(session: AgentSession, running: boolean, newest: boolean): SessionRow;

/** A history entry as its sentence without "; its log is <path>", and the
 * log's name (the path's last part) when its note names one. */
export interface HistoryLine {
  readonly text: string;
  readonly log: string | undefined;
}
export function historyLine(entry: HistoryEntry): HistoryLine;
```

```ts
// apps/desktop/src/task/plan-files.ts
/** The plan files the viewer lists: paths ending in ".md" with no part
 * starting with ".", in the factory's order. */
export function listedPlanFiles(files: readonly PlanFile[]): PlanFile[];

/** The file the viewer opens on: the first listed file named proposal.md,
 * else the first listed file; undefined when none is listed. */
export function openingPlanFile(files: readonly PlanFile[]): PlanFile | undefined;
```

```tsx
// apps/desktop/src/task/TaskAside.tsx
/** A box of the side saying what the task waits for, styled by `tone`
 * (`move` amber for "human", `move move-agent`, `move move-neutral`). */
function Move({ tone, title, children }: { tone: Tone; title: string; children?: ReactNode }): JSX.Element;
```

```css
/* apps/desktop/src/App.css */
.card-title { -webkit-line-clamp: 2; }             /* was 3 */
.card-head { display: flex; gap: 6px; align-items: baseline; }
.card-cancelled { opacity: 0.7; }
.tag { /* muted, neutral-soft background, small */ }
.strip-cards { grid-auto-columns: minmax(260px, 420px); }
.move-agent { border-color: var(--agent-soft); } .move-agent h2 { color: var(--agent); }
.move-neutral { border-color: var(--border); } .move-neutral h2 { color: var(--neutral); }
.history .when { width: auto; min-width: 52px; white-space: nowrap; }
```

## Call Stack

- Board card: `TaskCard` → `taskHeading(task)` (button text), `title={task.description}`; cancelled → `.card-cancelled` + `<span class="tag">Cancelled</span>` in `.card-head` beside the title, then `endedLabel(task)`; otherwise `statusOf(...)` line only (the `ago` line removed except "Added <ago>" for need "start").
- Strip: `WaitingCard` → `taskHeading(task)`, `title={task.description}`.
- Task screen top bar: `TaskScreen` → `TaskTitle` shows `taskHeading` only; `nextWaiting(waiting, slug)` → "Next waiting" button when defined.
- Overview: no `<h1>` status; `Sessions` → `sessionRow(session, running, session === newest)` → text, `tone-danger` when `failed`.
- Side: `TaskAside` → `needOf(...)` → `Move tone={moveTone(need)}` per need; new boxes for "agent" (`agentStatus(task)`, "This page updates when the agent is done.") and "limited" (`clock(queued.usage_limit_resets_at, now)`); `slugAndBranch(task.slug, task.branch)`; history → `historyLine(entry)` → text + "Open log" button → `app.show({ name: "log", slug, log })`.
- Plan: `PlanViewer` → `listedPlanFiles(files)` → list; initial selection `openingPlanFile(files)?.path`; the non-markdown `<pre>` branch goes.

## Test Plan

Group 1, component tests (through the screens and components):
   - `board/TaskCard.test.tsx`
     - `it("should show only the status line's time on a card")`: a building card with a phase clock reads "Agent is building · 1 h 05 min" and has no "<n> min ago" line.
     - `it("should head a card without trailing punctuation, the description as tooltip")`: description "Add a --due flag to the add command, and:" → button "Add a --due flag to the add command, and", title the whole description.
     - `it("should tag a cancelled card")`: a cancelled card shows the "Cancelled" tag beside its title and still reads "Cancelled 28 Nov".
   - `board/WaitingStrip.test.tsx`
     - `it("should head a waiting card without trailing punctuation, the description as tooltip")`.
   - `task/TaskScreen.test.tsx`
     - `it("should not say where the task stands in the top bar")`: building and waiting tasks: no "Agent is building" / "Waiting on you" in the top bar.
     - `it("should not head the overview with the status line")`: no level-1 "Agent is building".
     - `it("should hide Next waiting if no other task waits")`: the only waiting task shows no "Next waiting"; the existing walk tests click "Next waiting".
   - `task/TaskAside.test.tsx`
     - `it("should say an agent is at work beside the task")`: box "Agent is building" + "This page updates when the agent is done.".
     - `it("should say a task waits for the usage limit beside the task")`: box "Waiting for the usage limit" + "No agent starts until the Claude usage limit resets at 19:30.".
     - `it("should show the slug once if the branch is named like it")`: "add-due-dates".
     - `it("should show the branch if it is named otherwise")`: "add-due-dates · branch feature/due-dates".
     - `it("should open the log of a history entry")`: the stalled entry reads its sentence without the path; "Open log" opens the log dialog on `20261204T145054Z-building.jsonl`.
     - `it("should date a history entry from another day")`: "3 Dec 14:50" shown whole.
   - `task/ChecksPanel.test.tsx`
     - `it("should say a session that reported nothing failed")`: row "Building · Failed: exited with status 1"; existing rows "reported nothing" updated.
   - `task/PlanViewer.test.tsx`
     - `it("should open the plan on its proposal")`: files design, proposal, tasks → proposal shown.
     - `it("should list only the markdown files of a plan")`: `.openspec.yaml`, `notes.txt`, `specs/.draft.md` not listed.
Group 3, logic tests:
   - `board/task-text.test.ts`
     - `it("should head a task without trailing punctuation")`: ",", ":", ";", spaces trimmed; inner punctuation and "." kept.
     - `it("should say a queued task in the neutral tone")`: `statusOf` queued → `{ text: "Waiting for an agent: 2 of 2 in the queue", tone: "neutral" }`.
     - `it("should tone the side's box by whose move it is")`: `moveTone` for every need.
     - `it("should name the branch only if it differs from the slug")`: same, other, null.
     - `it("should find the next waiting task, wrapping to the first")`: after, wrap, from a non-waiting task.
     - `it("should find no next waiting task if no other task waits")`: [] and [self] → undefined.
     - `it("should word a session that reported nothing as failed")`: status 1, killed, timed out, ended by itself, no end.
     - `it("should word a session at the usage limit as stopped")`: not failed.
     - `it("should word a session that reported or runs as before")`: "reported done", "running", not failed.
     - `it("should split the log out of a history entry")`: text and `20261204T145054Z-building.jsonl`.
     - `it("should leave a history entry without a log whole")`: `log` undefined, text = `historySentence`.
   - `task/plan-files.test.ts`
     - `it("should list only markdown files that are not hidden")`.
     - `it("should open on proposal.md if it is listed")`.
     - `it("should open on the first listed file if there is no proposal")`, and undefined for none.
Group 4, end to end:
   - `e2e-tests/tests/cancel.spec.js`, step added to "a task whose agent is at work is cancelled from its screen and shows in Closed": the Closed card shows the "Cancelled" tag beside "Add due dates".
