# Design

## Review

- The card shows the time the task has spent in its phase while not blocked (the note), not the agent session's time; the Logs tab keeps the session's time.
- The server computes the clock, not the board: the board does not get the history with the task list, and the rules of what blocks a task live in the core.
- Derived from the stored history by replaying it, not a new stored field: existing tasks get it at once, no migration. The current state follows `blocked`, so only past intervals depend on the replay.
- Sent as `{ seconds, since }` (time before `since`, null while stopped), not a ready-made duration: the board ticks it every 30 s and the view does not change between reads.
- New types: `PhaseClock` (core), `PhaseClockView` (view), `PhaseClock` (desktop). Changed: `Task::phase_clock`, `TaskView.phase_clock`, `Task.phase_clock?`, `Task.agent_started_at?` (desktop).
- HTTP API: new `phase_clock` field in every task view. CLI text and stored files: none.
- Out of scope: the clock in the CLI's text view; the fake factory simulating a clock (it sends null); time spent in ready-to-build.
- Assumptions (note read as): the clock pauses while blocked and resumes on answer, not reset; a blocked card shows the frozen time; ready-to-build, the human's phase, has no clock.
- Risk: the replay mirrors the blocking rules of `Task` (needs-human, round cap, worktree missing, plan gap); a new way to block must be added to both. Tests cover each.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Phase clock of a task in an agent's phase
---
stateDiagram-v2
  [*] --> Running: enters the phase
  [*] --> Stopped: enters blocked (plan gap)
  Running --> Stopped: needs-human, round cap passed, worktree missing
  Stopped --> Running: answered
  Running --> [*]: leaves the phase
  Stopped --> [*]: leaves the phase
  class Running new
  class Stopped new
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/phase_clock.rs
/// How long a task has spent in its current phase while not blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseClock {
    /// Whole seconds counted before `since`.
    pub seconds: u64,
    /// When the clock last started; None while it is stopped.
    pub since: Option<DateTime<Utc>>,
}

impl PhaseClock {
    /// Replays `history` from the task's latest entry into `phase` (from != to;
    /// the first entry when there is none): starts on entering, unless the entry
    /// is a plan gap; stops on needs-human, worktree missing, and a gate failed or
    /// agent stalled that passes `phase.round_cap()` (counted since the phase
    /// entry or the last answer); starts again on answered.
    pub fn replay(phase: Phase, history: &[HistoryEntry]) -> Self;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The phase clock, in a phase an agent works in (`has_playbook`); None
    /// otherwise. Stopped whenever `blocked` is set.
    pub fn phase_clock(&self) -> Option<PhaseClock>;
}
// GATE_FAILED, AGENT_STALLED, WORKTREE_MISSING, ANSWERED become pub(crate).
```

```rust
// crates/factory-core/src/views/phase_clock_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseClockView {
    pub seconds: u64,
    /// RFC 3339; null while the task is blocked.
    pub since: Option<String>,
}

impl From<PhaseClock> for PhaseClockView {
    fn from(clock: PhaseClock) -> Self;
}
```

```rust
// crates/factory-core/src/views/task_view.rs
pub struct TaskView {
    // ...unchanged fields
    /// The time in the phase while not blocked; null where no agent works.
    #[serde(default)]
    pub phase_clock: Option<PhaseClockView>,
}
```

```ts
// apps/desktop/src/api/factory.ts
/** The time a task has spent in its phase while not blocked. */
export interface PhaseClock {
  /** Whole seconds counted before `since`. */
  seconds: number;
  /** When the clock last started; null while the task is blocked. */
  since: string | null;
}

export interface Task {
  // ...unchanged fields
  /** Absent from a factory server older than the field. */
  agent_started_at?: string | null;
  /** Null where no agent works; absent from a server older than the field. */
  phase_clock?: PhaseClock | null;
}
```

```ts
// apps/desktop/src/app/time.ts
/** A duration in seconds: "<1 min", "23 min", "1 h 05 min". `elapsed` uses it. */
export function lasted(seconds: number): string;
```

```ts
// apps/desktop/src/board/task-text.ts (private helpers)
/** The task's phase time, or null when not known: phase_clock null or absent, or since not a valid time. */
function phaseTime(task: Task, now: Date): string | null;
/** For how long the agent at work has run, or null when its start is null, absent or not a valid time. */
function agentElapsed(task: Task, now: Date): string | null;
```

## Call Stack

- Task view: `TaskView::from(Task)` → `task.phase_clock()` → `phase.has_playbook()` → `PhaseClock::replay(phase, &history)` → stopped (`since: None`, seconds up to the blocking entry) when `blocked` is set → `PhaseClockView::from(clock)`. Every reply built from `TaskSummary` (`GET /tasks`, command replies, `factory status --json`) gets it.
- Board card and task heading: `TaskCard` / `TaskScreen` → `statusOf(task, readiness, now, queued)` → the need's text → `phaseTime(task, now)` → `lasted(seconds + (since ? now - since : 0))` → `"<text> · <time>"`, or the text alone when `null`. The agent case no longer reads `agent_started_at`.
- Logs tab: `LogsTab` → `schedulerLine(status, project, slug, task, now)` → `agentElapsed(task, now)`; `null` → "An agent is at work.".

## Test Plan

1. Through the entry point
   - `crates/factory-core/src/api/tests.rs` (`Query::List`; expected views state `phase_clock` as a literal `PhaseClockView`, not derived)
     - `it_should_give_the_time_in_the_phase_of_a_task_at_work`: planning task entered at +60 s, agent started at +120 s, an agent running → `{ seconds: 0, since: +60 s }`.
     - `it_should_count_only_the_current_phase`: planned at 0, approved into building at +7200 s → `{ seconds: 0, since: +7200 s }`.
     - `it_should_stop_the_phase_clock_while_the_task_waits_on_a_human`: planning entered at 0, needs-human at +600 s, blocked → `{ seconds: 600, since: None }`.
     - `it_should_start_the_phase_clock_again_once_a_human_answers`: the same, answered at +3600 s → `{ seconds: 600, since: +3600 s }`.
     - `it_should_keep_the_phase_clock_running_while_the_gate_fails_under_the_cap`: building entered at 0, one gate failed at +60 s → `{ seconds: 0, since: 0 }`.
     - `it_should_stop_the_phase_clock_when_the_round_cap_is_passed`: building entered at 0, gate failed at +60, +120, +180 s, blocked → `{ seconds: 180, since: None }`.
     - `it_should_stop_the_phase_clock_when_the_worktree_is_lost`: building entered at 0, worktree missing at +300 s, blocked → `{ seconds: 300, since: None }`.
     - `it_should_start_the_phase_clock_stopped_after_a_plan_gap`: plan-gap move into planning at +60 s, answered at +120 s → `{ seconds: 0, since: +120 s }`.
     - `it_should_give_no_phase_clock_outside_the_phases_an_agent_works_in`: a ready-to-build task → `phase_clock: None`.
   - `apps/desktop/src/board/TaskCard.test.tsx`
     - `it("should show for how long the task has been in its phase on a card")` (replaces "should show for how long the agent has worked on a card"): `phase_clock: { seconds: 600, since: NOW - 55 min }` → "Agent is building · 1 h 05 min".
     - `it("should show the stopped phase time of a task that waits on you")`: `priority-levels` with `phase_clock: { seconds: 2400, since: null }` → "Waiting on you: 2 findings to decide · 40 min".
     - `it("should show a running agent without a time if the factory does not send its phase time")`: `export-list-as-json` with the `phase_clock` and `agent_started_at` keys deleted → "Agent is building", no text matching /NaN/.
   - `apps/desktop/src/task/LogsTab.test.tsx`
     - `it("should say an agent is at work if the factory does not send when it started")`: the same task with no `agent_started_at` key → the Logs tab starts with "An agent is at work.".
3. Below the entry point
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should leave the times out if they are not valid times")`: `phase_clock: { seconds: 0, since: "not a time" }` and `agent_started_at: "not a time"` → `statusOf(...).text` is "Agent is building" and `schedulerLine(...)` is `{ text: "An agent is at work.", danger: false }`.
4. End to end
   - `e2e-tests/tests/live-updates.spec.js`, step added to `the board follows an agent and another client without a reload`: after the first "Agent is planning", the Planning card's status reads exactly "Agent is planning · <1 min" (the real server's `phase_clock` reaches the card).
