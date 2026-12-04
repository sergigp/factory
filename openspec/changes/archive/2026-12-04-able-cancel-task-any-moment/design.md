# Design

## Review

- Decided (Q1=a): cancelled tasks show in the board's Closed column as "Cancelled <day> <Mon>"; phase stays `cancelled` everywhere else; the "<n> cancelled" link and dialog go, not kept beside it.
- Decided (Q2=a): cancel stops the agent at work first (SIGTERM group, 5 s, SIGKILL), records no stall; not refused with `already-running`, not left running.
- The stop is orchestrated by a dedicated server handler (`tasks::cancel`: `Scheduler::halt`, then `Factory::execute(Cancel)`), not inside `TaskCanceller`: only the server hosts agents, and the core has no scheduler.
- A session is stopped by its log path through `AgentHost` (`stop_session`), not by slug: slugs repeat across projects, a session log does not.
- A cancel refused after stopping an agent records a scheduler `problem`, so the task is not restarted at once; not restarted silently.
- New/changed types: `AgentHost` (+`stop_session`, `stops_session`), `Scheduler::halt`, `Halt` (new), `Run.halted`, `State.halted`, `tasks::cancel` handler; desktop `endedLabel`; `CancelledDialog` removed.
- HTTP API, CLI, stored files: none changed (`POST …/cancel` keeps its route, body and replies).
- Out of scope: cancel buttons on board cards; stopping an agent run by another process than the server; the fake board's timers.
- Assumptions: cancel waits at most 10 s for the stopped session, then cancels anyway; a project whose only tasks are cancelled shows columns, not the empty state; the cancel dialog adds "The agent at work on it is stopped." while `agent_running`.
- Risks: an agent killed mid-commit can leave a half-made commit on the kept branch (accepted: the branch is for recovery only); a gate check running during the cancel finishes on a removed worktree and its run fails quietly (no problem recorded: the run is halted).
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types the cancel of a running task touches
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  class AgentHost:::changed {
    +stop_session(log)
    +stops_session(log) bool
  }
  class ClaudeAgentRunner:::changed
  class Scheduler:::changed {
    +halt(key) Halt
  }
  class Halt:::new {
    +refused(error)
  }
  class Run:::changed {
    halted: bool
  }
  class State:::changed {
    halted: HashSet~TaskKey~
  }
  class TaskCanceller
  Scheduler --> State
  State --> Run
  Scheduler --> AgentHost
  ClaudeAgentRunner --> AgentHost
  Scheduler ..> Halt : returns
  Halt --> Scheduler
```

```mermaid
---
title: POST …/cancel while an agent is at work
---
sequenceDiagram
  box rgb(212,245,212) New
    participant H as tasks::cancel
    participant Ht as Halt
  end
  box rgb(255,241,194) Changed
    participant S as Scheduler
    participant A as AgentHost
    participant R as ClaudeAgentRunner (run thread)
  end
  box Unchanged
    participant F as Factory
    participant C as TaskCanceller
  end
  H->>S: halt(key)
  S->>S: state.halted += key, run.halted = true, wait for starts
  S->>A: stop_session(log)
  R->>A: stops_session(log) = true
  R->>R: stop(child, 5 s): SIGTERM, SIGKILL
  R-->>S: run fails "the agent was stopped: its task was cancelled" (no problem, no run-failed)
  S-->>H: Halt { stopped: true } once the session ended or 10 s
  H->>F: execute(project, Cancel { task, force })
  F->>C: cancel(slug, force)
  alt refused (e.g. work-would-be-lost)
    C-->>H: Err(error)
    H->>Ht: refused(error): problem recorded
  else cancelled
    C-->>H: Ok(task view)
  end
  H->>Ht: drop: state.halted -= key, wake
```

## Types & Signatures

```rust
// crates/factory-core/src/infrastructure/shared/agent_host.rs
#[derive(Debug, Clone)]
pub struct AgentHost {
    environment: Vec<(String, String)>,
    stop_grace: Duration,
    stopping: Arc<AtomicBool>,
    /// The logs of the sessions told to stop, each alone.
    stopped_sessions: Arc<Mutex<HashSet<PathBuf>>>,
}

impl AgentHost {
    /// Stops the session that logs to `log`, and no other; one not started yet never starts.
    pub fn stop_session(&self, log: &Path);
    pub fn stops_session(&self, log: &Path) -> bool;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_agent_runner.rs
const STOPPED_FOR_CANCEL: &str = "the agent was stopped: its task was cancelled";
const NOT_STARTED_FOR_CANCEL: &str = "the agent was not started: its task was cancelled";

// `run` bails NOT_STARTED_FOR_CANCEL when host.stops_session(&session.log), before spawning.
fn wait(child: Child, session: &AgentSession, host: &AgentHost) -> anyhow::Result<AgentExit>;
```

```rust
// crates/factory-server/src/scheduler/mod.rs
mod halt;
pub use halt::Halt;

/// How long a cancel waits, at most, for the session it stopped to end.
const HALT_GRACE: Duration = Duration::from_secs(10);

struct Run {
    key: TaskKey,
    requested: bool,
    starting: bool,
    log: Option<PathBuf>,
    /// Its task is being cancelled: it starts no further agent and its failure is no problem.
    halted: bool,
}

#[derive(Default)]
struct State {
    // … unchanged fields …
    /// The tasks being cancelled: no run starts for them.
    halted: HashSet<TaskKey>,
}

impl Scheduler {
    /// Readies a task for its cancel: no run starts for it until the `Halt` is dropped, its
    /// run starts no further agent, and the session at work on it is stopped. Returns once
    /// that session ended, or after HALT_GRACE.
    pub fn halt(&self, key: &TaskKey) -> Halt;
}

impl Scheduler {
    /// Records `message` as the task's problem, with the task's `updated_at` as read now.
    fn record_problem(&self, project: &ProjectSelector, key: &TaskKey, message: String);
}
```

```rust
// crates/factory-server/src/scheduler/halt.rs
const REFUSED_CANCEL: &str = "the agent was stopped for a cancel that was refused";

/// A task held out of the scheduler while it is cancelled; let go when dropped.
pub struct Halt {
    scheduler: Scheduler,
    key: TaskKey,
    /// Whether a session at work was stopped.
    stopped: bool,
}

impl Halt {
    /// The cancel was refused: a task whose agent was stopped gets the problem
    /// "<REFUSED_CANCEL>: <error message>"; one whose agent was not, nothing.
    pub fn refused(self, error: &ApiError);
}

impl Drop for Halt {
    /// Removes the task from `State.halted` and wakes the scheduler.
    fn drop(&mut self);
}
```

```rust
// crates/factory-server/src/http/tasks.rs
/// `POST …/cancel`: stops the agent at work on the task, if the scheduler runs one,
/// then cancels it. `act` no longer takes `cancel`.
pub async fn cancel(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    RawBody(body): RawBody,
) -> Answer;
```

```rust
// crates/factory-server/src/http/mod.rs (router, before the `{verb}` route)
.route(&format!("{task}/cancel"), post(tasks::cancel))
```

```rust
// crates/factory-server/src/test_support.rs
/// Agents that work until the host stops their session, then fail as the real runner does.
pub struct StoppableAgents {
    pub agents: Arc<InMemoryAgentRunner>,
    pub host: AgentHost,
}
impl AgentRunner for StoppableAgents { /* check, run, finds_worktree */ }

/// An agent that says it started and works until its session is stopped (at most LONG).
pub fn works_until_stopped(host: &AgentHost, started: Sender<()>) -> AgentScript;
```

```ts
// apps/desktop/src/board/task-text.ts
/** "Closed <day> <Mon>" or "Cancelled <day> <Mon>" for a task the factory is done with; undefined otherwise. */
export function endedLabel(task: Task): string | undefined;
```

```ts
// apps/desktop/src/app/app-context.ts — the `{ name: "cancelled" }` dialog is removed from the union.
// apps/desktop/src/dialogs/CancelledDialog.tsx, CancelledDialog.test.tsx — deleted.
```

## Call Stack

Cancel while an agent works (`POST /api/v1/projects/{p}/tasks/{t}/cancel {force}`):

1. `tasks::cancel` → `selector(project, &query)?`, `task_named(task, &query)`, `parse::<CancelRequest>(&body)?`
2. `run_blocking(move || …)`:
   1. `key = TaskKey { project: factory.project_name(&project)?, task }`
   2. `halt = scheduler.halt(&key)`:
      - under the state lock: `state.halted.insert(key)`; the run of `key`, if any: `run.halted = true`
      - `moved.wait_timeout_while(…, STARTING_GRACE, run of key is starting)`
      - run of `key` has `log: Some(log)` → `inner.agents.stop_session(&log)`, `stopped = true`
      - `moved.wait_timeout_while(…, HALT_GRACE, run of key still has a log)`
   3. `factory.execute(&project, Command::Cancel { task, force })` → `TaskCanceller::cancel(slug, force)` (unchanged)
   4. `Err(error)` → `halt.refused(&error)` → if `stopped`: `scheduler.record_problem(&nowhere().named(&key.project), &key, "<REFUSED_CANCEL>: <message>")`; return `Err(error)`
   5. `halt` dropped → `state.halted.remove(&key)`, `scheduler.wake()`
3. Meanwhile on the run's thread: `ClaudeAgentRunner::wait(child, session, host)` → `host.stops_session(&session.log)` → `stop(&mut child, host.stop_grace())` → `bail!(STOPPED_FOR_CANCEL)` → `TaskRunner::run_phase` `?` → `TaskRunner::log_failure` (factory log `run-failed`) → `Scheduler::drive` → `remember_problem` returns `false` (run halted) → `RunEvents::run_failed(false)` → `session_ended` notifies `moved` → `Place` dropped.

Scheduler while a task is halted:

- `admit(key)`: `state.halted.contains(key)` → `Admission::Passed`.
- `reserve(key, slug)`: halted → `Err(TaskError::AlreadyRunning(slug))`.
- `may_go_on(key, _)`: `run.halted` → `false`.
- `remember_problem(starting, error)`: the run of `starting.key` is halted → `false`.

Board: `Board` keeps every task (no cancelled filter, no cancelled link); `PHASES.map` puts `closed` and `cancelled` tasks in the Closed column (`task.phase === phase || (phase === "closed" && task.phase === "cancelled")`); `TaskCard` is quiet and shows `endedLabel(task)` when it is defined.

## Test Plan

1. Through the entry point
   - `crates/factory-server/src/http/tests.rs`
     - `it_should_stop_the_agent_at_work_on_a_task_it_cancels`: with `StoppableAgents`, a planning task whose agent works is cancelled through `POST …/cancel`; the reply is the task `cancelled`; the agent's session was stopped; once idle, status has `agent_running: false` and history has no `agent stalled`; no `run-failed` event was heard.
     - `it_should_record_a_problem_if_a_cancel_that_stopped_an_agent_is_refused`: worktree with 3 uncommitted files, no `force`; the reply is `work-would-be-lost`; the agent is stopped; the task stays in planning with `problem` "the agent was stopped for a cancel that was refused: the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force"; a timed pass starts no agent.
   - `crates/factory-server/src/scheduler/tests.rs`
     - `it_should_stop_the_session_of_a_task_it_halts`: `halt` while an agent works returns after the session ended; status lists nothing running; no `problem`, no `RunFailed` event.
     - `it_should_leave_the_other_runs_alone_when_it_halts_one`: two tasks at work, one halted; the other's session goes on and ends as scripted.
     - `it_should_start_no_further_agent_for_a_task_halted_while_getting_ready`: a run held in its preflight (`SlowToCheck`) is halted then released; no agent starts and the task is unchanged.
     - `it_should_start_no_run_for_a_halted_task`: while a `Halt` is held, `schedule` starts nothing for the task and `run` fails `already-running`; once dropped, a pass starts it.
     - `it_should_not_start_again_a_task_whose_cancel_was_refused`: `halt` stops an agent, `refused(work-would-be-lost)` records the problem; the status queue shows it and `schedule` starts nothing.
     - `it_should_record_no_problem_if_a_halt_that_stopped_nothing_is_refused`: `halt` of a task no agent runs, then `refused`; no problem.
   - `apps/desktop/src/board/Board.test.tsx`
     - `it("should show a column per phase with its tasks, the latest first")` (changed): Closed is "Closed · 5" with the two cancelled tasks among the closed ones, latest first.
     - `it("should count the tasks in progress and no cancelled tasks")` (replaces the cancelled count test): "5 tasks in progress", no "2 cancelled" button.
     - `it("should open the settings and a new task")` (replaces the test that also opened the cancelled dialog).
     - `it("should show the columns of a project whose only tasks are cancelled")`: no "No tasks in … yet"; the task is in Closed.
   - `apps/desktop/src/board/TaskCard.test.tsx`
     - `it("should show a cancelled card quietly with the day it was cancelled")`: "Cancelled 28 Nov", no status line, no button.
   - `apps/desktop/src/dialogs/CancelDialog.test.tsx`
     - `it("should say the agent at work is stopped")`: with `agent_running`, the list starts with "The agent at work on it is stopped."; without it, that line is absent.
2. Real adapters
   - `crates/factory-core/src/infrastructure/repositories/claude_agent_runner.rs`
     - `it_should_stop_the_agent_and_what_it_started_if_its_task_is_cancelled`: a script that starts a child and waits; `host.stop_session(&session.log)` ends the group within the grace; error "the agent was stopped: its task was cancelled".
     - `it_should_leave_an_agent_alone_if_another_task_is_cancelled`: `stop_session` of another log; the agent ends by itself with `Completed`.
     - `it_should_start_no_agent_whose_task_was_cancelled`: `stop_session` before `run`; error "the agent was not started: its task was cancelled" and no log file.
3. Below the entry point
   - `apps/desktop/src/board/task-text.test.ts`
     - `it("should say when a task the factory is done with ended")`: closed → "Closed 28 Nov", cancelled → "Cancelled 28 Nov", any other phase → undefined.
4. End to end
   - `e2e-tests/tests/cancel.spec.js`
     - `test('a task whose agent is at work is cancelled from its screen and shows in Closed')`: agent scripted to `hold` in planning; the user opens the task, "Cancel task", confirms; the notice "Cancelled. The branch <slug> is kept." shows; the Closed column has the card reading "Cancelled <date>"; `factory status` has `phase: cancelled` and `agent_running: false`.
   - `e2e-tests/tests/refusals.spec.js` (changed step): after the forced cancel, the card is in the Closed column instead of a "1 cancelled" link.
