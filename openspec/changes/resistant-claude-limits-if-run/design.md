# Design

## Review

- Usage limit read from the session's stream-json log after the process ends (`result.api_error == "usage_limit_reached"`, `resetsAt` of the last `rejected` `rate_limit_info`), not from the exit status or the human-readable text.
- A limited session that left nothing is not a stall and counts no round; the run ends after that phase, not looping into a new agent.
- One factory-wide wait in the scheduler (the account is shared by every agent), not a per-task or per-project hold.
- Interrupted phase restarts with a fresh agent after the reset, not `claude --resume` of the cut session (assumption: phases already resume from the worktree and task files).
- Wait ends at `resetsAt`; 15 minutes from now when unknown or already past (assumption: fixed, not configurable). A later wait is kept over an earlier one.
- `run <task>` bypasses the wait; resume of everything clears it (assumption: the human's way to say "try now").
- Changed types: `AgentExit::UsageLimited`, `Pauses.usage_limit_resets_at`, `SchedulerView.usage_limit_resets_at`, `Scheduler::new` takes a `Clock`; TS `SchedulerStatus.usage_limit_resets_at`, `Need` `limited`.
- Stored/API: `scheduler.json` gains optional `usage_limit_resets_at` (old files read as no wait); `GET /scheduler` and pause/resume answers gain `usage_limit_resets_at`; `scheduler status` text gains a `limit:` line.
- Out of scope: other API errors (overload, 5xx, per-minute 429), agents other than Claude Code, a board control to end the wait.
- Risk: Claude Code changes its stream-json fields → the limit is missed and sessions stall as today; fixtures copy a real log of Claude Code 2.1.336.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types the change touches
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class AgentExit {
    Completed
    Failed(Option~i32~)
    TimedOut
    UsageLimited(Option~DateTime~)
  }
  class ClaudeAgentRunner
  class TaskRunner
  class PhaseRun
  class RunEvents
  class Scheduler {
    clock: Arc~dyn Clock~
    wait_for_usage_limit(resets_at)
  }
  class Pauses {
    usage_limit_resets_at: Option~DateTime~
    waiting_for_usage_limit(resets_at, now)
    waits_for_usage_limit(now)
    usage_limit_wait(now)
  }
  class SchedulerView {
    usage_limit_resets_at: Option~String~
  }
  ClaudeAgentRunner --> AgentExit : returns
  TaskRunner --> PhaseRun : exit
  PhaseRun --> AgentExit
  RunEvents --> Scheduler : phase_ended
  Scheduler --> Pauses
  Scheduler --> SchedulerView : status
  class AgentExit:::changed
  class ClaudeAgentRunner:::changed
  class TaskRunner:::changed
  class RunEvents:::changed
  class Scheduler:::changed
  class Pauses:::changed
  class SchedulerView:::changed
```

```mermaid
---
title: An agent hits the usage limit
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant S as Scheduler
    participant R as TaskRunner
    participant C as ClaudeAgentRunner
    participant E as RunEvents
    participant P as Pauses
  end
  box Unchanged
    participant F as PauseRepository
  end
  S->>R: run(slug, events)
  R->>C: run(session)
  C-->>R: UsageLimited(resets_at) (from the session log)
  R->>R: log_session_end(started, log, exit)
  R->>R: settle(started, exit, log): task unchanged, no stall
  R->>E: phase_ended(run)
  E->>S: wait_for_usage_limit(resets_at)
  S->>P: waiting_for_usage_limit(resets_at, now)
  S->>F: save(pauses)
  alt save fails
    S->>S: eprintln "could not save the usage limit wait", wait still holds
  end
  R-->>S: TaskRun (loop ended after the limited phase)
  S->>S: release → schedule(): admit → Full while waits_for_usage_limit(now)
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/agent/agent_exit.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentExit {
    Completed,
    /// The process ended with this status, or was killed by a signal.
    Failed(Option<i32>),
    TimedOut,
    /// Claude's usage limit was reached: when it resets, if the log says.
    UsageLimited(Option<DateTime<Utc>>),
}
// Display: "the agent hit the Claude usage limit, which resets at <%Y-%m-%dT%H:%M:%SZ>" | "the agent hit the Claude usage limit"
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_agent_runner.rs
// AgentRunner::run: after `wait` returns Completed or Failed, the exit goes through:
/// The exit the session's log tells: `UsageLimited` when its last `result`
/// line says `usage_limit_reached`, else `exit`. An unreadable log keeps `exit`.
fn with_usage_limit(exit: AgentExit, log: &Path) -> AgentExit;
/// `resetsAt` of the last `rate_limit_info` with status `rejected`, in a
/// `rate_limit_event` line or in `api_error_params`.
fn usage_limit_reset(lines: &[serde_json::Value]) -> Option<DateTime<Utc>>;
```

```rust
// crates/factory-core/src/domain/services/task_runner.rs
/// Whether the run stops after this phase: its session hit the usage limit.
fn ends_run(run: &PhaseRun) -> bool;
// settle(&self, started: &Task, exit: AgentExit, log: &Path) -> Result<Task, TaskError>: unchanged signature;
// before `stall`, an `AgentExit::UsageLimited(_)` returns the task as found.
```

```rust
// crates/factory-core/src/views/scheduler_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerView {
    pub max_agents: usize,
    pub paused: bool,
    pub paused_projects: Vec<String>,
    /// Until when no agent starts from the queue, as RFC 3339 UTC with `Z`:
    /// Claude's usage limit was reached. None when it was not, or it reset.
    #[serde(default)]
    pub usage_limit_resets_at: Option<String>,
    pub running: Vec<RunningTaskView>,
    pub queue: Vec<QueuedTaskView>,
}
```

```rust
// crates/factory-server/src/scheduler/pauses.rs
/// How long the scheduler waits when the limit gives no reset time, or a past one.
pub const USAGE_LIMIT_RETRY_MINUTES: i64 = 15;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pauses {
    #[serde(rename = "paused", default)]
    pub all: bool,
    #[serde(rename = "paused_projects", default)]
    pub projects: BTreeSet<String>,
    /// Until when no agent starts from the queue. Absent in files of earlier versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_limit_resets_at: Option<DateTime<Utc>>,
}

impl Pauses {
    /// Waits until `resets_at`, or `USAGE_LIMIT_RETRY_MINUTES` from `now` when it is
    /// unknown or not after `now`; keeps a wait that ends later.
    pub fn waiting_for_usage_limit(self, resets_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Self;
    /// Whether the usage limit wait still holds at `now`.
    pub fn waits_for_usage_limit(&self, now: DateTime<Utc>) -> bool;
    /// The end of the wait, while it holds at `now`.
    pub fn usage_limit_wait(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>>;
}
// resumed(None) already returns Self::default(): it also ends the wait.
```

```rust
// crates/factory-server/src/scheduler/mod.rs
impl Scheduler {
    pub fn new(
        api: Api,
        events: EventBus,
        pauses: Arc<dyn PauseRepository>,
        agents: AgentHost,
        clock: Arc<dyn Clock>,
        max_agents: usize,
    ) -> anyhow::Result<Self>;
    /// Starts no agent from the queue until the usage limit resets. Saved like the
    /// pauses; a wait that cannot be saved still holds, said on the error stream.
    fn wait_for_usage_limit(&self, resets_at: Option<DateTime<Utc>>);
}
// Inner gains `clock: Arc<dyn Clock>`; `admit` answers Full and `may_go_on` false
// (unless the run was requested) while `pauses.waits_for_usage_limit(clock.now())`.
```

```rust
// crates/factory-server/src/scheduler/run_events.rs
impl RunObserver for RunEvents<'_> {
    /// Also starts the usage limit wait when the phase's session hit the limit.
    fn phase_ended(&self, run: &PhaseRun);
}
```

```rust
// crates/factory-server/src/server.rs
// Scheduler::new(api, events, pauses, agents, Arc::new(SystemClock), config.max_agents)
```

```ts
// apps/desktop/src/api/factory.ts
export interface SchedulerStatus {
  running: { project: string; task: string }[];
  queue: { project: string; task: string; paused: boolean; problem: string | null }[];
  /** Until when no agent starts: Claude's usage limit was reached. Null when it was not. */
  usage_limit_resets_at: string | null;
}
```

```ts
// apps/desktop/src/board/task-text.ts
export type Need = "start" | "questions" | "findings" | "blocked" | "plan" | "agent" | "not-ready"
  | "agent-idle" | "merge" | "queued" | "paused" | "limited" | "nothing";
export type QueueEntry = SchedulerStatus["queue"][number] & { place: number; of: number; usage_limit_resets_at: string | null };
export function queueEntry(status: SchedulerStatus | null, project: string, slug: string): QueueEntry | null;
// needOf: ... paused → "paused"; usage_limit_resets_at !== null → "limited"; else "queued"
// statusOf / schedulerLine: "Waiting: the Claude usage limit resets at <clock(resets, now)>" (schedulerLine ends with ".")
function needStatus(task: Task, readiness: Readiness, now: Date, queued?: QueueEntry | null): { text: string; tone: Tone };
```

```ts
// apps/desktop/src/api/fake-factory.ts
// scheduler() answers `usage_limit_resets_at: null` unless the fake is seeded with one.
```

```js
// e2e-tests/fakes/agent.mjs
// behaviour `usage-limit` (every phase): prints a `rate_limit_event` (status rejected,
// resetsAt one hour ahead), the synthetic assistant line and the `result` line with
// "api_error": "usage_limit_reached", as Claude Code 2.1.336 does, then exits 1.
```

## Call Stack

Agent hits the limit (server):
1. `Scheduler::drive(starting, slug, accepted)` → `run_task` → `TaskRunner::run(slug, &RunEvents)` → `drive(task, observer)`.
2. `run_phase(task, observer)` → `ClaudeAgentRunner::run(session)` → `wait(child, timeout, host)` → `Failed(Some(1))` → `with_usage_limit(exit, &session.log)` → reads the log lines as JSON → `UsageLimited(usage_limit_reset(lines))`.
3. `log_session_end(started, log, exit, started_at)` → `session-ended` with `exit.to_string()`.
4. `settle(started, exit, log)`: left / reported / new history as today; else `UsageLimited(_)` → `Ok(task)`; else `stall`.
5. `observer.phase_ended(&run)` → `RunEvents::phase_ended` → `Scheduler::wait_for_usage_limit(resets_at)` → `pauses.waiting_for_usage_limit(resets_at, clock.now())` → `PauseRepository::save(&pauses)` (error → `eprintln!`) → state updated.
6. `drive` loop: `ends_run(&run)` → break → `TaskRun`.
7. `Place` drop → `release(key)` → `wake()` → `schedule()` → `admit(key)` → `Admission::Full` while `pauses.waits_for_usage_limit(now)`.

Wait ends:
- Timed pass every `pass_interval_secs` → `schedule()` → `admit` → `waits_for_usage_limit(now)` false → runs start.
- `resume(None)` → `change_pauses(|p| p.resumed(None))` → saved without the wait → `schedule()`.
- `run(project, task)` → `reserve` (no wait check) → `may_go_on` true for `requested`.

Status:
- `status()` → `SchedulerView { usage_limit_resets_at: pauses.usage_limit_wait(now).map(|at| at.to_rfc3339_opts(SecondsFormat::Secs, true)), .. }` → `GET /scheduler`, `factory scheduler status` (`Display` adds the `limit:` line).

Board:
- `useBoard` → `factory.scheduler()` → `queueEntry(status, project, slug)` (copies `usage_limit_resets_at`) → `needOf` → `statusOf(task, readiness, now, queued)` → `needStatus(.., now, ..)`; Logs tab → `schedulerLine(status, project, slug, task, now)`.

## Test Plan

1. Through the entry point

   `crates/factory-core/src/domain/services/task_runner.rs`
   - `it_should_leave_the_task_as_it_was_if_the_agent_hit_the_usage_limit`: planning task with `failed_gates` 2, script returns `UsageLimited(Some(t))` without reporting → `TaskRun` with one phase (exit `UsageLimited(Some(t))`), task only gained `agent started`, `failed_gates` 2, not blocked, one session started.
   - `it_should_log_that_the_agent_hit_the_usage_limit`: factory log `session-ended` with ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z".
   - `it_should_end_the_run_if_the_agent_hit_the_usage_limit_after_reporting`: building agent reports done, gate passes, script returns `UsageLimited(None)` → task in verification, run has one phase, one session started.

   `crates/factory-server/src/scheduler/tests.rs`
   - `it_should_start_no_agent_until_the_usage_limit_resets`: `a-first`, `b-second`, `max_agents` 1, `a-first`'s agent limited an hour after the fixed clock → after idle, sessions = 1, both queued, status `usage_limit_resets_at` "2026-12-04T19:30:00Z".
   - `it_should_wait_fifteen_minutes_if_the_usage_limit_gives_no_reset_time`: `UsageLimited(None)` → status `usage_limit_resets_at` = clock + 15 min.
   - `it_should_keep_waiting_for_the_usage_limit_after_a_restart`: limited run, then a second scheduler over the same home → its status has the wait and a pass starts nothing.
   - `it_should_start_agents_again_once_the_usage_limit_resets`: `scheduler.json` with a wait before the fixed clock → a pass starts the waiting task, status `usage_limit_resets_at` null.
   - `it_should_keep_waiting_if_the_usage_limit_wait_cannot_be_saved`: `scheduler.json` made a directory after the scheduler started, agent limited → status still has the wait and a pass starts nothing.
   - `it_should_run_a_task_by_name_while_waiting_for_the_usage_limit`: wait saved in the future, `run` of a waiting task → `agent_running` true, its agent started.
   - `it_should_stop_waiting_for_the_usage_limit_on_resume`: wait in the future, `resume(None)` → status `usage_limit_resets_at` null, task started, `scheduler.json` without the field.
   - `it_should_not_start_the_next_phase_while_waiting_for_the_usage_limit`: `max_agents` 2; `b`'s agent hits the limit while `a`'s building agent waits, then `a` reports done → `a` in verification, queued, no verification agent started.

   `crates/factory-core/src/views/scheduler_view.rs`
   - `it_should_say_until_when_the_scheduler_waits_for_the_usage_limit`: text has `limit:      the Claude usage limit was reached; agents start again at 2026-12-04T19:30:00Z` after the `scheduler:` line.

   `apps/desktop/src/board/task-text.test.ts`
   - `it("should say a task waits for the usage limit to reset")`: queued entry, not paused, status with `usage_limit_resets_at` today 19:30 → need `limited`, status "Waiting: the Claude usage limit resets at 19:30", neutral, not waiting on you.
   - `it("should say a paused task waits for the scheduler while the usage limit holds")`: paused entry and a wait → need `paused`.
   - `it("should say in the scheduler line that the task waits for the usage limit")`: `schedulerLine` → "Waiting: the Claude usage limit resets at 19:30.", not danger.

2. Real adapters

   `ClaudeAgentRunner` (`claude_agent_runner.rs`, a script printing fixture lines copied from a real Claude Code 2.1.336 log)
   - `it_should_say_the_agent_hit_the_usage_limit_with_its_reset_time`: `rate_limit_event` rejected `resetsAt` 1796412600, assistant line, `result` with `usage_limit_reached`, exit 1 → `UsageLimited(Some(2026-12-04T19:30:00Z))`.
   - `it_should_say_the_agent_hit_the_usage_limit_without_a_reset_time`: only the `result` line, plus a non-JSON line → `UsageLimited(None)`.
   - `it_should_say_the_agent_failed_if_its_error_is_not_the_usage_limit`: `result` with `"api_error": "overloaded_error"`, exit 1 → `Failed(Some(1))`.
   - `it_should_say_the_agent_ended_if_its_rate_limit_was_allowed`: `rate_limit_event` allowed, successful `result`, exit 0 → `Completed`.

   `FilePauseRepository` (`file_pause_repository.rs`)
   - `it_should_find_the_usage_limit_wait_that_was_saved`: round trip; file text `{"paused": false, "paused_projects": [], "usage_limit_resets_at": "2026-12-04T19:30:00Z"}` pretty-printed.
   - `it_should_find_no_usage_limit_wait_in_a_file_of_an_earlier_version`: `{"paused": true, "paused_projects": ["api"]}` → `usage_limit_resets_at` None.

3. Below the entry point

   - `it_should_say_the_agent_hit_the_usage_limit` (`agent_exit.rs`): both `UsageLimited` texts.
   - `it_should_keep_the_later_usage_limit_wait` (`pauses.rs`): a wait to 19:30 then one to 18:00 → 19:30; then one to 20:00 → 20:00.

4. End to end

   `e2e-tests/tests/usage-limit.spec.js`
   - `test('the factory waits for the usage limit and starts again when resumed')`: planning scripted `usage-limit`; plan a task → card reads "Waiting: the Claude usage limit resets at <time>", `factory history` has no `agent stalled`; `factory scheduler resume` → the agent plans and the card reads "Waiting on you: approve the plan".
