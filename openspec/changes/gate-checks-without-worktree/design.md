# Design

## Review
- The check runner fails a check whose worktree folder does not exist, not the gate checker: the decision sits where the folder is used, every phase gets it at once, and the many gate/advance/run tests whose fake ports have no worktree keep passing checks.
- The detail `the task's worktree is missing` becomes one shared constant, used by `work committed` and the runner.
- New/changed public types and ports: `MISSING_WORKTREE` const; `CheckRunner::run` unchanged.
- HTTP API, CLI or stored-file format changes: none (a missing worktree now yields a gate report instead of an `internal` error).
- Out of scope: recreating a missing worktree; a dedicated error code; the agent start in a missing folder (still `could not run …`).
- Assumption: a worktree path that exists but is not a directory is left to `internal`.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures
```rust
// crates/factory-core/src/domain/gate/gate_check.rs
/// The detail of a check that needs the task's worktree when it is gone.
pub const MISSING_WORKTREE: &str = "the task's worktree is missing";
```

## Call Stack
`factory gate|advance` → `GateChecker::check(task)` → `run_checks` → `ShellCheckRunner::run(slug, check)` → `paths.worktree(slug)` absent → `GateCheck::fail(&check.name, MISSING_WORKTREE)`; present → `process::run("sh", ["-c", command], worktree)` as today.

## Test Plan
1. Behaviour tests
   - `it_should_fail_every_command_check_if_the_worktree_is_missing` (crates/factory-cli/src/cli/gate.rs): task in `building`, no worktree, real `ShellCheckRunner`, `[commands]` build/test/lint; the reply is `Ok` with `passed` false and `questions answered` passing, then `work committed`, `build`, `test`, `lint` all failing with `the task's worktree is missing`.
   - `it_should_count_a_round_if_the_worktree_is_missing` (crates/factory-cli/src/cli/advance.rs): `done` reported in `planning`, planning check `a plan exists`, no worktree, real `ShellCheckRunner`; the task stays in `planning` with `failed_gates` 1, `reported` null and history `gate failed: a plan exists`.
2. Infrastructure tests (shell check runner)
   - `it_should_fail_a_check_without_running_it_if_the_worktree_is_missing` (shell_check_runner.rs): no worktree folder, check `touch ran`; it fails with `the task's worktree is missing` and nothing is created.
