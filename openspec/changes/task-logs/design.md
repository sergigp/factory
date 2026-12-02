# Design

## Review

- Factory log in its own file `tasks/<slug>/logs/factory.jsonl`, not in task.json's history: an append must not touch `updated_at`, which the scheduler compares to decide a problem still holds (a history entry would make it retry every pass).
- Merged into the timeline when read (history + factory log + session logs), not written twice: history stays as it is for `factory history` and the side panel.
- The run writes its own failures (`TaskRunner`), not the scheduler: every run goes through it, the scheduler is unchanged.
- No new event kind, not `logged`: every append happens with a move or a failed run, both already announced with `changed`.
- Queue position and pauses are read live from `GET /scheduler` by the Logs tab, not logged: they are server-wide states that change every pass.
- Gate checks logged with the gate's existing `detail` (command, last 30 lines on failure), not a new output tail with an exit code.
- Session logs move to `logs/agents/`; old ones are neither migrated nor read (alpha).
- New: `TaskLogEntry`, `TaskLogEvent`, `Timeline`, `TimelineEntry`, port `TaskLogRepository` + `FileTaskLogRepository`, service `TimelineFinder`, `TimelineView`; TS `TimelineEntry`, `SchedulerStatus`, `Factory.timeline`, `Factory.scheduler`, `LogsTab`.
- API: `GET …/tasks/{t}/timeline`; CLI: `factory log <task>`; stored: `logs/factory.jsonl` (new), `logs/agents/` (moved).
- Out of scope: server-wide view, logging the app's "Run the checks now", retention.
- Risks: a failed append fails the move (honest, and task.json would fail on the same disk); session `seconds` is measured with the injected clock, so it is 0 under a fixed fake clock.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Task log types
---
classDiagram
  class TaskLogEntry {
    at: DateTime~Utc~
    phase: Phase
    event: TaskLogEvent
  }
  class TaskLogEvent {
    <<enum>>
    RunFailed(message)
    SessionEnded(log, ended, seconds)
    Gate(passed, checks)
  }
  class TaskLogRepository {
    <<trait>>
    append(slug, entry)
    list(slug) Vec~TaskLogEntry~
  }
  class FileTaskLogRepository
  class Timeline {
    merge(history, log, sessions) Timeline
  }
  class TimelineEntry {
    <<enum>>
    History(HistoryEntry)
    Session(SessionEntry)
    Gate
    RunFailed
  }
  class TimelineFinder
  class TaskRunner
  class TaskAdvancer
  class GateCheck
  class HistoryEntry
  TaskLogEntry --> TaskLogEvent
  TaskLogEvent --> GateCheck
  FileTaskLogRepository ..|> TaskLogRepository
  TaskRunner --> TaskLogRepository
  TaskAdvancer --> TaskLogRepository
  TimelineFinder --> TaskLogRepository
  TimelineFinder --> Timeline
  Timeline --> TimelineEntry
  TimelineEntry --> HistoryEntry
  class TaskLogEntry:::new
  class TaskLogEvent:::new
  class TaskLogRepository:::new
  class FileTaskLogRepository:::new
  class Timeline:::new
  class TimelineEntry:::new
  class TimelineFinder:::new
  class TaskRunner:::changed
  class TaskAdvancer:::changed
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```

```mermaid
---
title: A run writes to the factory log
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Log as TaskLogRepository
  end
  box rgb(255,241,194) Changed
    participant Runner as TaskRunner
    participant Adv as TaskAdvancer
  end
  box Unchanged
    participant Sched as Scheduler
    participant Agent as AgentRunner
  end
  Sched->>Runner: run(slug, observer)
  alt preflight or any error after the run lock
    Runner->>Log: append(slug, RunFailed{message})
    Runner-->>Sched: Err(error)
  else agent session
    Runner->>Agent: run(session)
    Agent-->>Runner: exit
    Runner->>Log: append(slug, SessionEnded{log, ended, seconds})
    Runner->>Adv: advance(slug)
    Adv->>Log: append(slug, Gate{passed, checks})
    Adv-->>Runner: Advancement
  end
```

```mermaid
---
title: Reading the timeline
---
sequenceDiagram
  box rgb(212,245,212) New
    participant Route as GET .../timeline
    participant Finder as TimelineFinder
    participant Log as TaskLogRepository
    participant TL as Timeline
  end
  box Unchanged
    participant Tasks as TaskFinder
    participant Files as text_files
  end
  Route->>Finder: find(slug)
  Finder->>Tasks: find(slug)
  alt no such task
    Tasks-->>Route: not-found
  end
  Finder->>Log: list(slug)
  Finder->>Files: list(paths.agent_logs_dir(slug))
  Finder->>TL: merge(task.history, entries, session_logs)
  TL-->>Route: TimelineView{slug, entries}
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task_log/task_log_entry.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskLogEntry { pub at: DateTime<Utc>, pub phase: Phase, #[serde(flatten)] pub event: TaskLogEvent }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum TaskLogEvent {
    RunFailed { message: String },
    SessionEnded { log: String, ended: String, seconds: u64 },
    Gate { passed: bool, checks: Vec<LoggedCheck> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedCheck { pub name: String, pub passed: bool, pub detail: String }
impl From<&GateCheck> for LoggedCheck;
```

```rust
// crates/factory-core/src/domain/task_log/timeline.rs
pub struct Timeline(pub Vec<TimelineEntry>);
pub enum TimelineEntry {
    History(HistoryEntry),
    Session { at: DateTime<Utc>, phase: Phase, log: String, ended: Option<String>, seconds: Option<u64>, outcome: Option<Outcome> },
    Gate { at: DateTime<Utc>, phase: Phase, passed: bool, checks: Vec<LoggedCheck> },
    RunFailed { at: DateTime<Utc>, phase: Phase, message: String },
}
/// A session log's start and phase, read from its name.
pub struct SessionStart { pub at: DateTime<Utc>, pub phase: Phase, pub log: String }
impl SessionStart { pub fn from_log_name(name: &str) -> Option<Self>; }
impl Timeline {
    /// Oldest first, factory log before history on a tie; `agent started` dropped.
    pub fn merge(history: Vec<HistoryEntry>, log: Vec<TaskLogEntry>, sessions: Vec<SessionStart>) -> Self;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/file_task_log_repository.rs
pub trait TaskLogRepository: Send + Sync {
    fn append(&self, slug: &TaskSlug, entry: &TaskLogEntry) -> anyhow::Result<()>;
    /// Appended order; unreadable lines skipped; no file = no entries.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<TaskLogEntry>>;
}
pub struct FileTaskLogRepository { paths: FactoryPaths }
```

```rust
// crates/factory-core/src/infrastructure/shared/factory_paths.rs
pub fn agent_logs_dir(&self, slug: &TaskSlug) -> PathBuf;   // tasks/<slug>/logs/agents
pub fn factory_log(&self, slug: &TaskSlug) -> PathBuf;      // tasks/<slug>/logs/factory.jsonl
pub fn session_log(&self, slug: &TaskSlug, stem: &str) -> PathBuf; // now under agent_logs_dir
```

```rust
// crates/factory-core/src/domain/services/timeline_finder.rs
pub struct TimelineFinder { finder: TaskFinder, log: Arc<dyn TaskLogRepository>, paths: FactoryPaths }
pub trait TimelineFinderApi: Send + Sync { fn find(&self, slug: &TaskSlug) -> Result<Timeline, TaskError>; }

// crates/factory-core/src/domain/services/task_runner.rs, task_advancer.rs
TaskRunner::new(..., task_log: Arc<dyn TaskLogRepository>, ...)
TaskAdvancer::new(tasks, gate_checker, pull_requests, task_log: Arc<dyn TaskLogRepository>, clock)

// crates/factory-core/src/api/query.rs, reply.rs; wiring.rs
Query::Timeline { task: String }
Reply::Timeline(TimelineView)
Services { pub timeline: TimelineFinder, .. }
```

```rust
// crates/factory-core/src/views/timeline_view.rs
#[derive(Serialize, Deserialize)] pub struct TimelineView { pub slug: String, pub entries: Vec<TimelineEntryView> }
#[derive(Serialize, Deserialize)] #[serde(tag = "kind", rename_all = "kebab-case")]
pub enum TimelineEntryView {
    History { at: String, phase: String, event: String, from: String, to: String, note: Option<String> },
    Session { at: String, phase: String, log: String, ended: Option<String>, seconds: Option<u64>, outcome: Option<String> },
    Gate { at: String, phase: String, passed: bool, checks: Vec<CheckView> },
    RunFailed { at: String, phase: String, message: String },
}
impl TimelineView { pub fn new(slug: &TaskSlug, timeline: Timeline) -> Self; }
impl fmt::Display for TimelineView; // text form of task-timeline
```

```rust
// crates/factory-server/src/http/tasks.rs (route in http/mod.rs: {task}/timeline)
pub async fn timeline(State(factory): State<Factory>, Segments((project, task)): OnTask, Params(query): Params<RequestQuery>) -> Answer;

// crates/factory-cli/src/cli/log.rs (+ Commands::Log { task } in cli/mod.rs, main.rs)
pub fn run(client: &Client, task: String) -> Result<TimelineView, CliError>;
```

```ts
// apps/desktop/src/api/factory.ts
export type TimelineEntry =
  | { kind: "history"; at: string; phase: Phase; event: string; from: Phase; to: Phase; note: string | null }
  | { kind: "session"; at: string; phase: Phase; log: string; ended: string | null; seconds: number | null; outcome: Outcome | null }
  | { kind: "gate"; at: string; phase: Phase; passed: boolean; checks: GateCheck[] }
  | { kind: "run-failed"; at: string; phase: Phase; message: string };
export type Outcome = "done" | "plan-gap" | "needs-human";
export interface SchedulerStatus { running: { project: string; task: string }[]; queue: { project: string; task: string; paused: boolean; problem: string | null }[] }
export interface AgentSession { at: string; phase: Phase; log: string; ended: string | null; seconds: number | null; outcome: Outcome | null } // was outcome: string | null
interface Factory { timeline(project: string, slug: string): Promise<TimelineEntry[]>; scheduler(): Promise<SchedulerStatus>; /* existing */ }

// apps/desktop/src/board/task-text.ts
export function sessionSentence(session: AgentSession, running: boolean): string;
export function schedulerLine(status: SchedulerStatus, project: string, slug: string): { text: string; danger: boolean } | null;

// apps/desktop/src/task/LogsTab.tsx
export function LogsTab({ task }: { task: Task }): JSX.Element;
```

## Call Stack

**Run failure**: `Scheduler::drive` → `TaskRunner::run(slug, observer)` → after `try_acquire_run` succeeds, any `Err(e)` from `ensure_ready` / `run_phase` → `task_log.append(slug, TaskLogEntry{at: clock.now(), phase: task.phase, RunFailed{message: e.to_string()}})` (append error ignored, `e` returned) → `Scheduler::remember_problem` as today.

**Session end**: `TaskRunner::run_phase` → `started_at = clock.now()` → `agents.run(&session)?` → `task_log.append(slug, SessionEnded{log: file name of session.log, ended: exit.to_string(), seconds})` → `settle(...)`.

**Gate round**: `TaskAdvancer::advance(slug)` → `check_gate(&task)` → if `task.requires_gate()`: `task_log.append(slug, Gate{passed: gate.passed(), checks})` → `task.advance(&gate, now)` → `tasks.save`.

**Timeline**: `GET …/timeline` → `ask(factory, project, Query::Timeline{task})` → `queries::timeline(services, task)` → `services.timeline.find(&slug)` → `TaskFinder::find` (not-found) → `task_log.list(slug)` + `text_files::list(paths.agent_logs_dir(slug))` → `SessionStart::from_log_name` each → `Timeline::merge(task.history, entries, sessions)` → `TimelineView::new`.

**Logs query**: `queries::logs` → `text_files::list(paths.agent_logs_dir(slug))` (was `logs_dir`); `log` likewise.

**App**: `useTaskDetail` → `HttpFactory.task(project, slug)` fetches `…/timeline` instead of `…/logs`; `sessions` = its `session` entries. `TaskScreen` → tabs "Task" | "Logs" → `LogsTab` → `factory.timeline(project, slug)` + `factory.scheduler()` (failure → no line) → `schedulerLine(...)`, entries reversed → rows (`historySentence`, `sessionSentence`, gate row with `CheckList`, run-failed).

## Test Plan

### 1. Behaviour

Core API (`crates/factory-core/src/api/tests.rs`):
1. `it_should_show_the_history_of_a_task_as_its_timeline`: a task created then started has timeline entries `history created`, `history started`.
2. `it_should_fail_the_timeline_of_a_missing_task`: `not-found`, "task 'ghost' not found".
3. `it_should_log_a_refused_run_without_changing_the_task`: preflight fails, timeline has `run-failed` with the "cannot run …" message, task `updated_at` and history unchanged.
4. `it_should_log_nothing_when_the_task_is_already_running`: run lock held elsewhere, no new entry.
5. `it_should_log_how_a_session_ended`: agent exits with status 1, timeline `session` has `ended` "the agent exited with status 1" and its log name.
6. `it_should_show_a_session_once_without_its_agent_started_entry`: no `history` entry `agent started` in the timeline.
7. `it_should_give_a_session_the_outcome_its_agent_reported`: agent reports `done`, `outcome` `done`.
8. `it_should_give_a_session_no_outcome_when_its_agent_reported_nothing`: stall, `outcome` null.
9. `it_should_show_a_session_without_an_end_when_none_is_logged`: log file only, `ended` and `seconds` null.
10. `it_should_log_a_failed_gate_round_with_every_check`: `gate` entry, `passed` false, every check with its detail.
11. `it_should_log_a_passing_gate_round`: `gate` entry `passed` true.
12. `it_should_log_nothing_for_a_gate_query`: `Query::Gate` leaves the timeline unchanged.
13. `it_should_put_the_gate_round_before_its_history_entry`: same `at`, `gate` then `history gate failed`.
14. `it_should_list_session_logs_from_the_agents_folder_only`: `logs` lists `logs/agents/*`, not `factory.jsonl` nor an old `logs/*.jsonl`; `log` of `factory.jsonl` is `log-not-found`.
15. `it_should_remove_the_factory_log_with_the_task`.

Views (`crates/factory-core/src/views/timeline_view.rs`):
16. `it_should_print_a_session_line`: "… [building]  session <log>: the agent exited with status 1, 1m 15s, reported nothing".
17. `it_should_print_a_failed_gate_with_its_checks`: pass/FAIL lines, detail indented 10 spaces.
18. `it_should_say_a_task_has_nothing_logged`: "<slug>  nothing logged".

CLI (`crates/factory-cli/src/cli/log.rs`):
19. `it_should_show_the_timeline_of_a_task`.

HTTP (`crates/factory-server/src/http/tests.rs`):
20. `it_should_answer_the_timeline_of_a_task`: 200 `{slug, entries}`.
21. `it_should_refuse_the_timeline_of_a_missing_task`: 404 `not-found`.

App (Vitest):
22. `http-factory.test.ts` `it("should read the sessions from the timeline")`: `task()` asks `…/timeline`, sessions carry outcome.
23. `task-text.test.ts` `it("should say how a session ended and what it reported")`.
24. `task-text.test.ts` `it("should say why no agent started from the scheduler")`: problem, queue place, paused, running, none.
25. `TaskScreen.test.tsx` `it("should switch between the task and its logs")`.
26. `LogsTab.test.tsx` `it("should list the timeline latest first")`.
27. `LogsTab.test.tsx` `it("should say why no agent started")`.
28. `LogsTab.test.tsx` `it("should read the newest session without an end as running")`.
29. `LogsTab.test.tsx` `it("should open a failed gate round to show its checks")`.
30. `LogsTab.test.tsx` `it("should show the timeline still when the scheduler cannot be read")`.
31. `LogsTab.test.tsx` `it("should show a danger notice when the timeline cannot be read")`.
32. `ChecksPanel.test.tsx` `it("should show each session's outcome")`.

### 2. Infrastructure

`FileTaskLogRepository`:
33. `it_should_read_back_entries_in_the_order_they_were_appended`: stored as one JSON object per line with `at`, `kind`, `phase`.
34. `it_should_skip_lines_it_cannot_read`: truncated and unknown-kind lines skipped.
35. `it_should_read_no_entries_without_a_factory_log`.

`FactoryPaths`:
36. `it_should_put_session_logs_in_the_agents_folder` (and the existing numbering test under `logs/agents/`).
