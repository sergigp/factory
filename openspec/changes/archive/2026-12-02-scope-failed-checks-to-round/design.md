# Design

## Review
- Decision: derive `failed_checks` from history within the round window, not store it on the task (no stored-format change, no migration).
- Decision: the window starts at the latest history entry that moved the task (`from` ≠ `to`) or an `answered` entry: the same two points where `failed_gates` resets. `decided` does not reset the count, so it does not close the window.
- Decision: a stall does not clear `failed_checks`; a gate failure earlier in the same window still shows, because the next agent still has to fix it.
- Types/ports: none new; only the body of the task's failed-checks query changes.
- HTTP API, CLI, stored files: none (same `failed_checks` field, new values only in the stale cases).
- Out of scope: what counts as a stall (an agent that asks a question then exits is already counted; a human `decide` during a run suppressing a stall is left as is).
- Assumption: tests sit next to the existing pin `it_should_show_the_checks_that_failed_last_only_while_in_their_phase` in `crates/factory-cli/src/cli/status.rs`, seeding history with `after(...)` and reading `failed_checks` through `factory status`.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan
Behaviour tests (`crates/factory-cli/src/cli/status.rs`, through `factory status`):
1. `it_should_show_the_checks_of_a_failed_gate_after_a_stall_in_the_same_phase`: building, `gate failed: lint`, `agent started`, `agent stalled`, `failed_gates` 2 → `failed_checks` is `lint`. Expected to pass already (regression).
2. `it_should_not_show_the_checks_of_an_earlier_phase_after_a_stall`: building `gate failed: lint`, then `done` building→verification, `agent started`, `agent stalled` in verification, `failed_gates` 1 → `failed_checks` is null.
3. `it_should_not_show_the_checks_from_before_an_answer_after_a_stall`: building `gate failed: test`, `answered`, `agent started`, `agent stalled`, `failed_gates` 1 → `failed_checks` is null.

No infrastructure tests: no adapter changes.
