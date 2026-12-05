## Review

- Plan gap detected by the server (`plan_gap` on the task view), not by parsing `blocked` ("plan gap: …") in the app: the board card has only the task, not its history.
- `plan_gap` is derived (latest phase move is `plan-gap` and `blocked` is still the reason it set), not stored: no stored-file change, old tasks get it.
- The decision is required in the app only; `factory answer` and `POST …/answer` keep accepting no comment (assumption: the brief is about the task screen, and CLI compatibility stays).
- Phase path, history dedupe, note cut and log link are pure functions in the app over `/history` and `/timeline`, not new server fields.
- The "agent started" → session link matches by phase and time (log name second ≤ entry, after the previous agent start), not a log name stored in the history (old entries have none).
- New/changed types: Rust `PlanGap`, `PlanGapView`, `Task::plan_gap`, `TaskView.plan_gap`; TS `PlanGap`, `Task.plan_gap`, `Need` + `"plan-gap"`, `PhaseStep`, `HistoryLine`; components `PlanGapPanel`, `PlanGapDecision`, `PhasePath`, `HistoryList`.
- API: every task JSON gains `plan_gap` (`{ from, reason }` or null). CLI text output, HTTP routes, stored files: unchanged.
- Assumed: note cut at 140 characters; plan-gap waiting card offers no "Open worktree"; the Logs tab keeps full notes (dedupe and cut are the side's history only); the fake factory sends a "plan" decision straight back to planning blocked by the gap, as the server's verification agent would.
- Out of scope: requiring the decision on the server, linking sessions in the Logs tab, a "more" in the Logs tab.
- Risk: a session whose log was never written leaves its agent start with no link, by design; an existing e2e test (`findings.spec.js`) and the history/phase tests change their expected texts.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Plan gap on the task view (Rust) and what the app derives from it
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class Task {
    +plan_gap() Option~PlanGap~
  }
  class PlanGap {
    +from: Phase
    +reason: Option~String~
  }
  class TaskView {
    +plan_gap: Option~PlanGapView~
  }
  class PlanGapView {
    +from: String
    +reason: Option~String~
  }
  class HistoryEntry
  class TsTask["Task (TS)"] {
    +plan_gap?: PlanGap | null
  }
  class Need["Need (TS)"] {
    plan-gap
  }
  class PhaseStep["PhaseStep (TS)"]
  class HistoryLine["HistoryLine (TS)"]
  Task --> PlanGap : derives
  Task --> HistoryEntry : history
  TaskView --> PlanGapView
  PlanGapView ..> PlanGap : from
  TsTask ..> TaskView : JSON
  Need ..> TsTask : needOf
  PhaseStep ..> HistoryEntry : phasePath
  HistoryLine ..> HistoryEntry : historyLines
  class Task:::changed
  class PlanGap:::new
  class TaskView:::changed
  class PlanGapView:::new
  class TsTask:::changed
  class Need:::changed
  class PhaseStep:::new
  class HistoryLine:::new
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/plan_gap.rs
/// The plan gap that blocks a task: the phase it sent the task back
/// from, and the agent's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanGap {
    pub from: Phase,
    pub reason: Option<String>,
}
```

```rust
// crates/factory-core/src/domain/task/mod.rs
pub mod plan_gap;
```

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The plan gap blocking the task: its latest phase move is a
    /// `plan-gap` entry and `blocked` is still `plan_gap_reason(<its note>)`.
    pub fn plan_gap(&self) -> Option<PlanGap>;
}
```

```rust
// crates/factory-core/src/views/plan_gap_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanGapView {
    pub from: String,
    pub reason: Option<String>,
}

impl From<PlanGap> for PlanGapView {
    fn from(gap: PlanGap) -> Self;
}
```

```rust
// crates/factory-core/src/views/mod.rs
pub mod plan_gap_view;
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // … existing fields …
    /// Where a plan gap sent the task back from, and why, while it blocks
    /// the task; null otherwise.
    #[serde(default)]
    pub plan_gap: Option<PlanGapView>,
}
// From<Task>: plan_gap: task.plan_gap().map(PlanGapView::from)
```

```ts
// apps/desktop/src/api/factory.ts
/** Where a plan gap sent a task back from, and the agent's reason. */
export interface PlanGap {
  from: Phase;
  reason: string | null;
}

export interface Task {
  // … existing fields …
  /** The plan gap blocking the task; null otherwise, absent from a server older than the field. */
  plan_gap?: PlanGap | null;
}
```

```ts
// apps/desktop/src/board/task-text.ts
export type Need =
  | "start" | "questions" | "findings" | "plan-gap" | "blocked" | "plan" | "agent"
  | "not-ready" | "agent-idle" | "merge" | "queued" | "paused" | "nothing";

export function needOf(task: Task, readiness: Readiness, queued?: QueueEntry | null): Need; // blocked + plan_gap → "plan-gap"
export function needWaitsOnYou(need: Need): boolean; // + "plan-gap"
export function waitingSentence(task: Task, readiness: Readiness): string; // "Sent back from <Phase>: the plan must change."
// needStatus "plan-gap" → "Waiting on you: decide how the plan changes"
```

```ts
// apps/desktop/src/task/phase-path.ts
export interface PhaseStep {
  readonly phase: Phase;
  /** 1 the first time the task entered the phase, 2 the second… */
  readonly pass: number;
}

/** The phases the task went through, oldest first: the first entry's `from`, then each move's `to`. */
export function phasePath(history: readonly HistoryEntry[]): PhaseStep[];

/** "Planning", or "Planning · 2nd pass". */
export function stepLabel(step: PhaseStep): string;
```

```ts
// apps/desktop/src/task/history-lines.ts
export const NOTE_LIMIT = 140;

export interface HistoryLine {
  readonly at: string;
  /** The sentence, its note cut to NOTE_LIMIT characters and "…" when longer. */
  readonly sentence: string;
  /** The whole sentence when the note was cut; null otherwise. */
  readonly full: string | null;
  /** The log of the session an `agent started` entry started; null otherwise. */
  readonly log: string | null;
}

/** The history as the side says it, oldest first: a `done` or `plan-gap` move repeating
 * the latest report's note drops it, long notes are cut, agent starts carry their log. */
export function historyLines(history: readonly HistoryEntry[], sessions: readonly AgentSession[]): HistoryLine[];
```

```tsx
// apps/desktop/src/task/PlanGapPanel.tsx
/** Where a plan gap sent the task back from, what to decide, and that the code stays. */
export function PlanGapPanel({ task, sessions }: { task: Task; sessions: AgentSession[] }): JSX.Element;
```

```tsx
// apps/desktop/src/task/PlanGapDecision.tsx
/** The required decision for the planner, sent as the answer's comment. */
export function PlanGapDecision({ slug, onDone }: { slug: string; onDone(): void }): JSX.Element;
```

```tsx
// apps/desktop/src/task/PhasePath.tsx
/** The list "Phase path", or nothing while the task never left the backlog. */
export function PhasePath({ history }: { history: HistoryEntry[] }): JSX.Element | null;
```

```tsx
// apps/desktop/src/task/HistoryList.tsx
/** The history latest first, each line with "more"/"less" when cut and "Open log" when linked. */
export function HistoryList({ slug, history, sessions }: { slug: string; history: HistoryEntry[]; sessions: AgentSession[] }): JSX.Element;
```

```ts
// apps/desktop/src/api/fake-task.ts
export function answer(fake: FakeTask, given: Answer, now: Date): FakeTask; // a "plan" decision: answered, "reported plan-gap" (note "the plan must answer: <summaries>"), "plan-gap" move to planning, blocked "plan gap: <note>"
export function startAgent(fake: FakeTask, now: Date): FakeTask; // + "agent started" entry and an open session at `now`
export function settle(fake: FakeTask): FakeTask; // + derives plan_gap as the factory does
```

## Call Stack

1. Task view (CLI `status`/`list`, HTTP task and board reads): `TaskView::from(task)` → `task.plan_gap()` → last history entry with `from != to`; if its event is `plan-gap` and `task.blocked == Some(plan_gap_reason(entry.note))` → `PlanGap { from: entry.from, reason: entry.note }` → `.map(PlanGapView::from)` (`from` as the phase's string).
2. Board: `WaitingStrip` → `isWaitingOnYou(task, …)` → `needOf(task, readiness)` → `"plan-gap"` (after questions, findings) → `WaitingCard` → `waitingSentence(task)` → `Sent back from ${phaseLabel(task.plan_gap.from)}: the plan must change.`; "Decide" → `app.go({ name: "task", slug })`. `TaskCard` → `statusOf` → `needStatus` → "Waiting on you: decide how the plan changes".
3. Task screen: `TaskScreen` → `TaskMain` → `needOf` `"plan-gap"` → `PlanGapPanel({ task, sessions })` → heading, reason, code-kept sentence, `Sessions`. `TaskAside` → `need === "plan-gap"` → `PlanGapDecision({ slug, onDone })` → `app.act(() => sendAnswer(app.project, slug, { questions: {}, findings: {}, comment }))` → `factory.answer` → `POST …/tasks/{t}/answer` → `app.notify("Decision sent. An agent resumed planning.")` → `onDone()`.
4. Phase path: `TaskAside` → `PhaseSection` → `PhasePath({ history: detail.history })` → `phasePath(history)` → `steps.length > 1` → `<ol aria-label="Phase path">` of `stepLabel(step)`, last with `aria-current="step"`.
5. History: `TaskAside` → `HistoryList({ slug, history: detail.history, sessions: detail.sessions })` → `historyLines(history, sessions)` → reversed → each item: `sentence` (+ "more" → `full`, "less"), `log` → "Open log" → `app.show({ name: "log", slug, log })`.

## Test Plan

1. Through the entry point
   - Rust, `crates/factory-core/src/api/tests.rs`:
     - `it_should_say_where_a_plan_gap_sent_the_task_back_from`: a building task that reported `plan-gap` R, `Command::Advance`, then `Query::Status` → the view's `plan_gap` is `{ from: "building", reason: Some(R) }`.
     - `it_should_give_no_plan_gap_once_the_task_is_answered`: that task answered → `plan_gap` None.
     - `it_should_give_no_plan_gap_if_the_task_is_blocked_for_another_reason`: a plan-gap task whose worktree goes missing → `plan_gap` None, `blocked` the missing-worktree reason.
   - Frontend (fake factory; a plan gap made by answering `priority-levels`' findings with "plan"):
     - `board/WaitingStrip.test.tsx` `it("should say where a plan gap sent the task back from and offer to decide")`: card reads "Sent back from Verification: the plan must change.", offers "Decide" and no "Open worktree"; "Decide" opens the task screen.
     - `task/TaskScreen.test.tsx` `it("should show a plan gap as the question to decide")`: heading "Sent back from Verification: the plan must change", the reason under "To decide", the code-kept sentence, no "Run the checks now".
     - `task/TaskAside.test.tsx` `it("should send the decision on a plan gap to the planner")`: typed decision, "Send decision, plan again" → the answer's comment is the text; board with "Decision sent. An agent resumed planning.".
     - `task/TaskAside.test.tsx` `it("should fail to send a decision on a plan gap if none is written")`: empty or blank field → button disabled, task still blocked.
     - `task/TaskAside.test.tsx` `it("should show the phases the task went through, with the pass of a phase it came back to")`: after feedback on `add-due-dates` the "Phase path" reads Backlog, Planning, Ready to build, "Planning · 2nd pass", the last current.
     - `task/TaskAside.test.tsx` `it("should show no phase path for a task in the backlog")`.
     - `task/TaskAside.test.tsx` `it("should show the reason of a plan gap once in the history")`: "The agent found a gap in the plan: R." and "Back to Planning for a gap in the plan.".
     - `task/TaskAside.test.tsx` `it("should cut a long note in the history behind more")`: feedback of 300 characters → 140 characters + "…" and "more"; "more" → whole text and "less"; "less" → cut again.
     - `task/TaskAside.test.tsx` `it("should open the log of the session an agent started from the history")`: after "Start agent" on an idle task, "An agent started <phase>." offers "Open log" → dialog "Agent session" with that log's name.
3. Below the entry point
   - `board/task-text.test.ts` `it("should ask for a decision if a plan gap blocks the task")`: `needOf` → "plan-gap", waits on you, status "Waiting on you: decide how the plan changes"; a blocked task with `plan_gap` absent → "blocked".
   - `task/phase-path.test.ts` `it("should list the phases in the order the task entered them")`.
   - `task/phase-path.test.ts` `it("should count the passes of a phase the task came back to")`: 2nd, 3rd, 4th labels.
   - `task/phase-path.test.ts` `it("should give only the backlog for a task that never left it")`.
   - `task/history-lines.test.ts` `it("should drop the note of a move that repeats the report before it")`: `done` and `plan-gap`.
   - `task/history-lines.test.ts` `it("should keep the note of a move that says something else")`.
   - `task/history-lines.test.ts` `it("should cut a note longer than 140 characters")`: sentence and full.
   - `task/history-lines.test.ts` `it("should keep a note of 140 characters whole")`.
   - `task/history-lines.test.ts` `it("should link an agent start to the session it started")`: session in the same second, same phase.
   - `task/history-lines.test.ts` `it("should link no session if none started after the previous agent start")`.
4. End to end
   - `e2e-tests/tests/findings.spec.js` `a finding decided as "change the plan" sends the task back to planning` (changed steps): the waiting card reads "Sent back from Verification: the plan must change." and "Decide" opens the plan-gap panel with the reason under "To decide"; the "Phase path" ends with "Planning · 2nd pass"; the history shows the reason once; "Open log" on an "An agent started verification." entry opens the log dialog; "Your decision for the planner" filled and "Send decision, plan again" sent; the revised plan carries the decision.
