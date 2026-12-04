# Design

## Review

- Time is the summed run time of the phase's agent sessions, not the time in the phase (user's decision).
- A session without a cost adds nothing, and its phase's cost gets a "+" mark and a title (user's decision). The app does not estimate a cost from the log's message lines.
- The server reads usage from the session log's last 256 KiB, not the whole file: the largest logs today are 8.5 MB, and the timeline reads every log.
- The domain keeps the cost in micro-dollars (`u64`), so `TimelineEntry` and `Reply` stay `Eq`; the view writes it as the number `cost_usd`.
- The desktop sums per phase from the sessions it already gets. No new HTTP route.
- New types: `SessionUsage`, `SessionUsageView`, TS `SessionUsage`, `PhaseUsage`. Changed: `SessionStart`, `TimelineEntry::Session`, `TimelineEntryView::Session`, TS `AgentSession`.
- HTTP / CLI JSON: `session` entries of the timeline gain `usage` (additive). Text form and stored files: none.
- Out of scope: usage on the board's cards, in the CLI text form, cache-read and input tokens, a price table.
- Assumption: the `result` line format is Claude Code's `stream-json` (`total_cost_usd`, `usage.output_tokens`, `usage.cache_creation_input_tokens`); another agent's log reads as `usage: null`.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Session usage types
---
classDiagram
  class SessionUsage {
    +cost_micros: u64
    +output_tokens: u64
    +cache_write_tokens: u64
    +from_log_tail(tail) Option~SessionUsage~
  }
  class SessionStart {
    +at
    +phase
    +log
    +usage: Option~SessionUsage~
  }
  class TimelineEntry_Session {
    +usage: Option~SessionUsage~
  }
  class SessionUsageView {
    +cost_usd: f64 as micros
    +output_tokens: u64
    +cache_write_tokens: u64
  }
  class AgentSession_ts {
    +usage: SessionUsage | null
  }
  class PhaseUsage_ts {
    +phase
    +seconds
    +costUsd
    +outputTokens
    +cacheWriteTokens
    +withoutCost
  }
  SessionStart --> SessionUsage
  TimelineEntry_Session --> SessionUsage
  SessionUsageView ..> SessionUsage : from
  AgentSession_ts ..> SessionUsageView : JSON
  PhaseUsage_ts ..> AgentSession_ts : sums
  class SessionUsage:::new
  class SessionUsageView:::new
  class PhaseUsage_ts:::new
  class SessionStart:::changed
  class TimelineEntry_Session:::changed
  class AgentSession_ts:::changed
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
```

```mermaid
---
title: Usage from the agent logs to the side of the task screen
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant Finder as TimelineFinder
    participant Aside as TaskAside
  end
  box rgb(212,245,212) New
    participant Files as text_files::tail
    participant Usage as SessionUsage
    participant Sum as phaseUsage
  end
  Finder->>Files: tail(log path, 256 KiB)
  alt file unreadable
    Files-->>Finder: Err → TaskError
  else
    Files-->>Finder: text
    Finder->>Usage: from_log_tail(text)
    Usage-->>Finder: Some(usage) or None
  end
  Note over Finder: Timeline::merge(history, log, sessions) → TimelineView JSON
  Aside->>Sum: phaseUsage(detail.sessions)
  Sum-->>Aside: PhaseUsage[] in pipeline order
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task_log/session_usage.rs
/// What one agent session used, as its log's final result line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionUsage {
    pub cost_micros: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
}

impl SessionUsage {
    /// From the last line of `tail` that is a JSON object with `type`
    /// `result` and every field; None otherwise.
    pub fn from_log_tail(tail: &str) -> Option<Self>;
}
```

```rust
// crates/factory-core/src/domain/task_log/timeline.rs
pub struct SessionStart { pub at, pub phase, pub log, pub usage: Option<SessionUsage> }
impl SessionStart {
    pub fn with_usage(self, usage: Option<SessionUsage>) -> Self;
}
pub enum TimelineEntry { …, Session { …, usage: Option<SessionUsage> }, … }
```

```rust
// crates/factory-core/src/infrastructure/shared/text_files.rs
/// At most the last `bytes` of the file, as text.
pub fn tail(path: &Path, bytes: u64) -> anyhow::Result<String>;
```

```rust
// crates/factory-core/src/views/timeline_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionUsageView {
    #[serde(with = "micro_dollars")]
    pub cost_usd: u64,
    pub output_tokens: u64,
    pub cache_write_tokens: u64,
}
// TimelineEntryView::Session gains `usage: Option<SessionUsageView>` (#[serde(default)])
```

```ts
// apps/desktop/src/api/factory.ts
export interface SessionUsage { cost_usd: number; output_tokens: number; cache_write_tokens: number }
// AgentSession and the "session" TimelineEntry gain `usage: SessionUsage | null`
```

```ts
// apps/desktop/src/task/usage.ts
export interface PhaseUsage { phase: Phase | "total"; seconds: number; costUsd: number; outputTokens: number; cacheWriteTokens: number; withoutCost: number }
export function phaseUsage(sessions: AgentSession[]): PhaseUsage[]; // pipeline order, then total; [] without sessions
export function tokenCount(count: number): string; // "512", "60.3k", "1.3M"
export function dollars(usd: number): string; // "$4.23"
```

```tsx
// apps/desktop/src/task/UsageSection.tsx
export function UsageSection({ sessions }: { sessions: AgentSession[] }): JSX.Element | null;
```

## Call Stack

Timeline (CLI `factory log --json`, `GET …/tasks/:slug/timeline`):
1. `TimelineFinder::find(slug)` → `sessions(slug)`
2. for each log name: `SessionStart::from_log_name(name)` → `text_files::tail(agent_logs_dir/name, 256 * 1024)` → `SessionUsage::from_log_tail(&text)` → `start.with_usage(usage)`
3. `Timeline::merge(history, log, sessions)` → `TimelineEntry::session(start, …)` carries `usage`
4. `TimelineView::new` → `SessionUsageView::from(usage)`

Task screen:
1. `http-factory` `sessionOf(entry)` copies `usage` (null when missing, for an older server)
2. `TaskAside` renders `<UsageSection sessions={detail.sessions} />` above "History"
3. `UsageSection` → `phaseUsage(sessions)` → rows with `lasted(seconds)`, `dollars(costUsd)` + "+" when `withoutCost > 0`, `tokenCount(…)`

## Test Plan

Behaviour, core API (`crates/factory-core/src/api/tests.rs`):
1. `it_should_give_a_session_the_usage_its_log_ends_with`: a log ending in a `result` line → `usage` with cost, output and cache-write tokens.
2. `it_should_give_a_session_no_usage_while_its_log_has_no_result`: a log of `assistant` lines only → `usage` None.
3. `it_should_give_a_session_no_usage_when_its_result_line_is_cut_short`: `{"type":"result","total_cost_usd":1.` → None.
4. `it_should_give_a_session_no_usage_when_its_result_lacks_a_field`: a `result` line without `usage.cache_creation_input_tokens` → None.
5. `it_should_read_the_usage_of_the_last_result_line`: two `result` lines → the second's usage.
6. `it_should_print_a_session_line_the_same_with_usage`: text form of a session with usage equals the one without.

Behaviour, HTTP router (`crates/factory-server/src/http/tests.rs`):
7. `it_should_answer_the_timeline_with_the_usage_of_each_session`: JSON `usage` is `{"cost_usd": 1.04, "output_tokens": 9982, "cache_write_tokens": 59690}`, and `null` without a result line.

Behaviour, desktop:
8. `http-factory.test.ts` `it("should read the usage of each session from the timeline")`: usage copied; a session entry without `usage` reads as null.
9. `TaskAside.test.tsx` `it("should show the usage of each phase above the history, with a total")`: the "Two phases" scenario, rows in pipeline order, section before "History".
10. `it("should say the tokens of a phase in thousands and millions")`: "60.3k output · 224.8k cache write", "512 output · 1.3M cache write".
11. `it("should mark the cost of a phase with a run without a cost yet")`: "$7.40+", title "1 run without a cost yet", total ends in "+".
12. `it("should count an agent at work as a run without a cost yet")`: "$0.00+".
13. `it("should leave a session without a duration out of the run time")`.
14. `it("should hide the usage of a task without sessions")`.

Infrastructure, `text_files`:
15. `it_should_read_a_short_file_whole_as_its_tail`.
16. `it_should_read_only_the_last_bytes_of_a_long_file`.
17. `it_should_fail_to_read_the_tail_of_a_missing_file`.
