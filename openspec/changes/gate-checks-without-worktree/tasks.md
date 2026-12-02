# Tasks

## 1. Walking skeleton

- [x] 1.1 Add `MISSING_WORKTREE` to `domain/gate/gate_check.rs` and use it for `work committed`'s missing-worktree detail in the gate checker; no behaviour change. Done when `scripts/run-tests.sh --rust` passes.
- [x] 1.2 Move `MISSING_WORKTREE` to `domain/worktree/worktree.rs`; add `Task::lose_worktree` (returns `self`), `AgentRunner::finds_worktree` (real and fake return `true`), `InMemoryAgentRunner::without_worktree` (returns `self`), and the call in `TaskRunner::run_phase`. No behaviour change. Done when `scripts/run-tests.sh --rust` passes.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_fail_every_command_check_if_the_worktree_is_missing`: `factory gate` on a building task without a worktree reports `work committed`, `build`, `test`, `lint` failing with `the task's worktree is missing` instead of an `internal` error.
- [x] 2.2 `it_should_count_a_round_if_the_worktree_is_missing`: `factory advance` in planning without a worktree fails the gate on `a plan exists` and counts a round.
- [x] 2.3 `it_should_block_a_task_whose_worktree_is_missing_instead_of_starting_its_agent`: a run blocks the task with `the task's worktree is missing` and history `worktree missing`, and starts no agent.

## 3. Infrastructure adapters (TDD)

### Shell check runner
- [x] 3.1 `it_should_fail_a_check_without_running_it_if_the_worktree_is_missing`: the runner never starts `sh` for a missing worktree and fails the check with `the task's worktree is missing`.

### Claude agent runner
- [x] 3.2 `it_should_not_find_a_worktree_that_is_gone`: `finds_worktree` is false for a session whose worktree folder does not exist, true when it exists.

## 4. Verification

- [x] 4.1 Run `scripts/run-tests.sh --lint --rust --web`; all pass.
- [x] 4.2 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and the scheduler paused, plan a task with a declared planning check, remove its worktree, then check that `factory --json gate <task>` lists the check failing with `the task's worktree is missing`, and that `factory report <task> done` + `factory advance <task>` keeps it in `planning` with `failed_gates` 1; stop the server and delete the temporary `FACTORY_HOME`.
- [ ] 4.3 Re-run `scripts/run-tests.sh --lint --rust --web` after tasks 1.2-3.2; all pass.
- [ ] 4.4 Manual (agent): as in 4.2, with the agent command set to `true`, `factory run <task>` on a planning task with `done` reported and its worktree removed; `factory --json status <task>` shows it in `planning`, `failed_gates` 1, blocked with `the task's worktree is missing`, waiting on `human`, and its last history event is `worktree missing`.
