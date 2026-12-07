## Review
- Rows: phase badge + lower-case words, no notes, counts or durations (user's call: board = fast info, task screen = detail).
- Typed `details` next to `note`, not a parsed note: the factory knows the exit and the open questions/findings when it records the entry.
- Only `agent stalled` and `needs-human` get details: they are the rows whose words depend on more than the event name. Other events: event name + phase is enough.
- `needs-human` `on` decided by the factory from open questions, then findings awaiting a decision, not by the agent's `--reason` text.
- Entries stored without details: rows fall back to today's note-prefix parse for `needs-human`, "agent stalled" otherwise. No migration.
- New types: `HistoryDetails`, `StallExit`, `WaitingOn` (Rust); `HistoryDetails` (TS). Changed: `HistoryEntry`, `Task::stall`, `Task::report`, `OutcomeReporter::new`, `TimelineEntryView::History`, `ActivityWhat`.
- Stored format: `task.json` history entries gain optional `details` (left out when none). HTTP: timeline/activity `history` entries gain `details` (null when none). CLI text form unchanged.
- Out of scope: merging a phase run's rows into one, Failures filter membership, task screen Activity document.
- Assumption: `AgentExit::UsageLimited` never stalls (the runner returns before), mapped to `ended` for totality.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams
Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: History details
---
classDiagram
  class HistoryEntry {
    at
    event
    from
    to
    note
    details: Option~HistoryDetails~
  }
  class HistoryDetails {
    <<enum>>
    AgentStalled(exit: StallExit)
    Waiting(on: WaitingOn)
  }
  class StallExit {
    <<enum>>
    Ended
    Failed
    Killed
    TimedOut
  }
  class WaitingOn {
    <<enum>>
    Questions
    Findings
    Other
  }
  class AgentExit
  HistoryEntry --> HistoryDetails
  HistoryDetails --> StallExit
  HistoryDetails --> WaitingOn
  AgentExit ..> StallExit : from
  class HistoryEntry:::changed
  class HistoryDetails:::new
  class StallExit:::new
  class WaitingOn:::new
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
```

```mermaid
---
title: Needs-human report
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant OR as OutcomeReporter
    participant T as Task
  end
  box Unchanged
    participant Q as QuestionRepository
    participant F as FindingRepository
  end
  OR->>Q: list(slug)
  OR->>F: list(slug)
  OR->>T: report(outcome, note, risk, waiting_on, now)
  T->>T: block → history needs-human + Waiting{on}
```

## Types & Signatures
```rust
// crates/factory-core/src/domain/task/history_details.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum HistoryDetails {
    AgentStalled { exit: StallExit },
    Waiting { on: WaitingOn },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StallExit { Ended, Failed, Killed, TimedOut }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitingOn { Questions, Findings, Other }

impl From<AgentExit> for StallExit { fn from(exit: AgentExit) -> Self; }
impl WaitingOn {
    /// Open questions first, then findings awaiting a decision.
    pub fn of(questions: &[Question], findings: &[Finding]) -> Self;
}
```
```rust
// crates/factory-core/src/domain/task/history_entry.rs
pub struct HistoryEntry {
    // …
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<HistoryDetails>,
}
```
```rust
// crates/factory-core/src/domain/task/task.rs
pub fn stall(self, reason: String, exit: StallExit, now: DateTime<Utc>) -> Self;
/// `waiting_on` is recorded only with a needs-human outcome.
pub fn report(self, outcome: Outcome, note: Option<String>, risk: Option<RiskReport>,
              waiting_on: WaitingOn, now: DateTime<Utc>) -> Result<Self, TaskError>;
```
```rust
// crates/factory-core/src/domain/services/outcome_reporter.rs
pub fn new(tasks: Arc<dyn TaskRepository>, questions: Arc<dyn QuestionRepository>,
           findings: Arc<dyn FindingRepository>, clock: Arc<dyn Clock>) -> Self;
```
```rust
// crates/factory-core/src/views/timeline_view.rs
History { at, phase, event, from, to, note, details: Option<HistoryDetails> }
```
```ts
// apps/desktop/src/api/factory.ts
export type HistoryDetails =
  | { kind: "agent-stalled"; exit: "ended" | "failed" | "killed" | "timed-out" }
  | { kind: "waiting"; on: "questions" | "findings" | "other" };
// timeline history entry: + details: HistoryDetails | null
```
```ts
// apps/desktop/src/board/activity-rows.ts
export type ActivityWhat =
  | { kind: "text"; phase: Phase; text: string; tone: ActivityTone }
  | { kind: "move"; from: Phase; to: Phase; note: string | undefined; tone: ActivityTone };
```

## Call Stack
- Stall: `TaskRunner::settle` → `TaskRunner::stall(task, exit, log)` → `Task::stall(reason, StallExit::from(exit), now)` → `with_history("agent stalled", …, Some(AgentStalled{exit}))`.
- Needs-human: `OutcomeReporter::report(slug, outcome, note, risk)` → `questions.list(slug)`, `findings.list(slug)` (only for `NeedsHuman`) → `WaitingOn::of` → `Task::report(…, waiting_on, now)` → `block` → `with_history("needs-human", …, Some(Waiting{on}))`.
- Board: `GET …/activity` → `TimelineEntryView::History{details}` → `activityRow(entry)` → `{kind:"text", phase, text, tone}` → `ActivityColumn` renders `<PhaseBadge phase/>` + text.

## Test Plan
Behaviour (Rust):
1. `it_should_record_how_a_stalled_agent_exited` (task_runner): agent exits 1 without a report → `agent stalled` entry details `AgentStalled{Failed}`.
2. `it_should_record_a_timed_out_stall` (task_runner): timeout → `AgentStalled{TimedOut}`.
3. `it_should_record_that_a_needs_human_report_waits_on_questions` (api): open question + needs-human → `Waiting{Questions}`.
4. `it_should_record_that_a_needs_human_report_waits_on_findings` (api): finding needs decision, no open question → `Waiting{Findings}`.
5. `it_should_record_that_a_needs_human_report_waits_on_something_else` (api): neither → `Waiting{Other}`.
6. `it_should_carry_history_details_in_the_timeline` (api): timeline JSON has `details` on `agent stalled`, null on `started`.

Behaviour (TypeScript, `activity-rows.test.ts` / `ActivityColumn.test.tsx`):
7. `should say a gate, a session and a failed run with their phase`: "checks passed"/"checks failed"/"agent started"/"run failed" + phase, no message.
8. `should say a reported outcome with its phase`: `reported done` → "agent done", `reported plan-gap` → "plan gap".
9. `should say how a stalled agent ended`: failed/killed/timed-out/none → crashed/killed/timed out/stalled, red.
10. `should say what a stop for you waits on`: details questions/findings/other → words, amber.
11. `should say what a stop for you waits on from its note when it has no details` (replaces the count tests).
12. `should say other events in a few words`: route auto/human, answered, rebased, comment, created, unknown event.
13. `should show the phase badge before the words of a text row` (ActivityColumn; replaces "without a phase badge").

Infrastructure (files):
14. `it_should_read_a_history_entry_stored_without_details` (file_task_repository).
15. `it_should_store_history_details_only_when_set` (file_task_repository).
