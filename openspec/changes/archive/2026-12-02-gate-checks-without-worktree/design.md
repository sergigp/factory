# Design

## Review
- The check runner fails a check whose worktree folder does not exist, not the gate checker: the decision sits where the folder is used, every phase gets it at once, and the many gate/advance/run tests whose fake ports have no worktree keep passing checks.
- A run blocks a task whose worktree folder is missing at once, not counting rounds (no agent can fix a missing folder) nor refusing the run (nothing would show it on the board).
- The task runner asks the agent runner port whether the session's worktree exists, not the worktrees port: `Ports::fake` has no worktrees, so ~100 tests that run agents would block; the fake agent runner says it exists unless told otherwise.
- `MISSING_WORKTREE` moves to `domain/worktree/worktree.rs`: the gate and the task both use it.
- New/changed public types and ports: `MISSING_WORKTREE` const; `Task::lose_worktree`; `AgentRunner::finds_worktree`; `CheckRunner::run` unchanged.
- HTTP API, CLI or stored-file format changes: none (a missing worktree now yields a gate report instead of an `internal` error, and a run blocks the task instead of failing).
- Out of scope: recreating a missing worktree; a dedicated error code.
- Assumption: a worktree path that exists but is not a directory is left to `internal`.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures
```rust
// crates/factory-core/src/domain/worktree/worktree.rs
/// What is said of a task whose worktree folder is gone.
pub const MISSING_WORKTREE: &str = "the task's worktree is missing";
```
```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The task's worktree is gone: no agent can work, a human must.
    pub fn lose_worktree(self, now: DateTime<Utc>) -> Self;
}
```
```rust
// crates/factory-core/src/infrastructure/repositories/claude_agent_runner.rs
pub trait AgentRunner: Send + Sync {
    /// Whether the session's worktree is there for the agent to work in.
    fn finds_worktree(&self, session: &AgentSession) -> bool;
}
impl InMemoryAgentRunner {
    pub fn without_worktree(self) -> Self;
}
```

## Call Stack
- `factory gate|advance` → `GateChecker::check(task)` → `run_checks` → `ShellCheckRunner::run(slug, check)` → `paths.worktree(slug)` absent → `GateCheck::fail(&check.name, MISSING_WORKTREE)`; present → `process::run("sh", ["-c", command], worktree)` as today.
- `TaskRunner::run(slug, observer)` → `run_phase(task, observer)` (nothing reported) → `session_for(task)` → `agents.finds_worktree(&session)` false → `block_without_worktree(slug)`: under the task's lock, `task.lose_worktree(now)` → `tasks.save` → `PhaseRun { exit: None, log: None, .. }`; the task waits on a human so the run loop ends. True → `record_start` → `agents.run(&session)` as today.

## Test Plan
1. Behaviour tests
   - `it_should_fail_every_command_check_if_the_worktree_is_missing` (crates/factory-cli/src/cli/gate.rs): task in `building`, no worktree, real `ShellCheckRunner`, `[commands]` build/test/lint; the reply is `Ok` with `passed` false and `questions answered` passing, then `work committed`, `build`, `test`, `lint` all failing with `the task's worktree is missing`.
   - `it_should_count_a_round_if_the_worktree_is_missing` (crates/factory-cli/src/cli/advance.rs): `done` reported in `planning`, planning check `a plan exists`, no worktree, real `ShellCheckRunner`; the task stays in `planning` with `failed_gates` 1, `reported` null and history `gate failed: a plan exists`.
   - `it_should_block_a_task_whose_worktree_is_missing_instead_of_starting_its_agent` (crates/factory-core/src/domain/services/task_runner.rs): a task in `planning` waiting on its agent, agent runner `without_worktree()`; the run returns the task blocked with `the task's worktree is missing`, last history event `worktree missing`, and the agent runner ran no session.
2. Infrastructure tests
   - Shell check runner: `it_should_fail_a_check_without_running_it_if_the_worktree_is_missing` (shell_check_runner.rs): no worktree folder; the check fails with `the task's worktree is missing` and nothing is created.
   - Claude agent runner: `it_should_not_find_a_worktree_that_is_gone` (claude_agent_runner.rs): a session whose worktree folder does not exist → `finds_worktree` is false; an existing folder → true.
