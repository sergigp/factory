# Tasks

## 1. Walking skeleton

- [ ] 1.1 Add `TaskError::WorkWouldBeLostOnClose(u32)` (code `work-would-be-lost`, with its row in the errors code test), the `configs` parameter of `TaskCloser::new` wired in `wiring.rs`, `TaskCanceller::open_pull_request` (same behaviour as today's lookup, cancel order unchanged), `TaskCloser::ensure_clean` returning `Ok(())`, and the fake knobs `InMemoryWorktreeRepository::failing_removal`, `FakePullRequestRepository::failing_lookup` / `failing_close` (stored, not yet honoured). Done when `scripts/run-tests.sh --rust` passes with no new tests.

## 2. Behaviour (TDD)

- [ ] 2.1 `it_should_leave_the_pull_request_open_if_the_worktree_cannot_be_removed` (cli/cancel.rs): `failing_removal` makes cancel fail `internal` with the PR still open and task and worktree unchanged; drives the fake honouring `failing_removal` and the detach-before-close order.
- [ ] 2.2 `it_should_remove_the_worktree_and_keep_the_task_if_the_pull_request_cannot_be_closed` (cli/cancel.rs): `failing_close` makes cancel fail `internal`, worktree gone, branch kept, task unchanged; drives the fake honouring `failing_close`.
- [ ] 2.3 `it_should_finish_a_cancel_whose_pull_request_could_not_be_closed` (cli/cancel.rs): a planning task with no worktree and an open PR is cancelled and its PR closed.
- [ ] 2.4 `it_should_change_nothing_if_the_pull_request_cannot_be_looked_up` (cli/cancel.rs): `failing_lookup("HTTP 502: Bad Gateway")` makes cancel fail `internal` with task and worktree unchanged; drives the fake honouring `failing_lookup`.
- [ ] 2.5 `it_should_fail_to_close_if_uncommitted_work_would_be_lost` (cli/close.rs): merged PR and 3 uncommitted files make close fail with the whole `work-would-be-lost` JSON, task `published`, worktree and branch kept; drives `ensure_clean` (existing close tests in cli/close.rs and api/tests.rs gain a config in their setup).

## 3. Infrastructure adapters (TDD)

No adapter changes: the git and `gh` adapters are untouched.

## 4. Verification

- [ ] 4.1 `scripts/run-tests.sh --lint --rust --web` passes.
- [ ] 4.2 Manual (agent): build the binary, start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` and `HOME` in a temp dir, a fake `gh` first on `PATH` (logs calls, `pr view` reports OPEN or MERGED) and the scheduler paused. (a) Plan a task, lock its worktree with `git worktree lock`, run `factory --json cancel`: it fails `internal`, the fake `gh` log has no `pr close`, the task is still `planning`; unlock and cancel again: it succeeds and `pr close` is logged. (b) Put a task in `published` with an untracked file in its worktree and a MERGED PR, run `factory --json close`: it fails with code `work-would-be-lost` and the worktree still exists. Stop the server and delete the temp dir.
