# Design

## Review
- Cancel order: check uncommitted files → look up PR → detach worktree → close open PR → save. Discarded: save first with best-effort cleanup, which changes the reply and can leave orphaned worktrees.
- A failing `gh pr close` still leaves a partial cancel (worktree gone, task live). Retrying finishes it through the existing "worktree already gone" path. No rollback (re-creating the worktree) is attempted.
- Close checks for uncommitted files with the same worktree lookup cancel uses, after the merged check, so close now reads the config for the base branch (a missing config gives `not-initialised`). Discarded: a new port method that counts uncommitted files without a base branch.
- `TaskError::WorkWouldBeLost` becomes `{ files, remedy }` with `CANCEL_REMEDY` / `CLOSE_REMEDY`, so close's message has no `--force` (close has no such flag). Discarded: a second variant with the same code, which breaks the one-code-per-variant test.
- Changed: `TaskCloser::new` takes a `ConfigRepository`. Fakes gain failure knobs: `InMemoryWorktreeRepository::failing_removal`, `FakePullRequestRepository::failing_lookup` / `failing_close`.
- HTTP API, CLI flags, stored files: none. `close` can newly answer `work-would-be-lost`; clients already show any code's message.
- Out of scope: the no-config case for cancel without `--force`; stopping a running agent on cancel; docs wording.
- Assumption: the real git and `gh` adapters are unchanged, so there are no infrastructure tests.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/errors.rs
pub const CANCEL_REMEDY: &str = "commit them or pass --force";
pub const CLOSE_REMEDY: &str = "commit or delete them, then close again";
#[error("the task's worktree has {files} uncommitted file(s) that would be lost; {remedy}")]
WorkWouldBeLost { files: u32, remedy: &'static str }, // was WorkWouldBeLost(u32); code(): "work-would-be-lost"
```

```rust
// crates/factory-core/src/domain/services/task_closer.rs
pub struct TaskCloser { /* + */ configs: Arc<dyn ConfigRepository> }
impl TaskCloser {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self;
    fn ensure_clean(&self, slug: &TaskSlug) -> Result<(), TaskError>;
}
```

```rust
// crates/factory-core/src/domain/services/task_canceller.rs
impl TaskCanceller {
    fn open_pull_request(&self, slug: &TaskSlug) -> Result<Option<PullRequest>, TaskError>; // replaces close_open_pull_request
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/git_worktree_repository.rs (test-support)
impl InMemoryWorktreeRepository {
    /// `delete` and `detach` fail with `problem` and change nothing.
    pub fn failing_removal(self, problem: &str) -> Self;
}

// crates/factory-core/src/infrastructure/repositories/github_pull_request_repository.rs (test-support)
impl FakePullRequestRepository {
    /// `find` fails with `problem`.
    pub fn failing_lookup(self, problem: &str) -> Self;
    /// `close` fails with `problem` and leaves the pull request open.
    pub fn failing_close(self, problem: &str) -> Self;
}
```

## Call Stack

Cancel (`TaskCanceller::cancel(slug, discard_work)`):
1. `finder.find(slug)` → `task.cancel(now)` (illegal-move)
2. if the phase had a worktree:
   1. `ensure_nothing_is_lost(slug, discard_work)` → `configs.find()`, `worktrees.find(&Worktree::for_task(slug, base))` (work-would-be-lost)
   2. `open_pull_request(slug)` → `pull_requests.find(slug)`, keep it only if `is_open()` (internal)
   3. `worktrees.detach(slug)` (internal)
   4. if open: `pull_requests.close(&pull_request)` (internal)
3. `tasks.save(&cancelled)`

Close (`TaskCloser::close(slug)`):
1. `finder.find(slug)?.close(now)` (illegal-move)
2. `ensure_merged(slug)` (pull-request-not-merged)
3. `ensure_clean(slug)` → `configs.find()` (not-initialised), `worktrees.find(&Worktree::for_task(slug, base))`; dirty → `WorkWouldBeLost { files: n, remedy: CLOSE_REMEDY }`
4. `worktrees.delete(slug)` → `tasks.save(&closed)`

## Test Plan

Behaviour tests, through the CLI with fakes (`crates/factory-cli/src/cli/cancel.rs`, `close.rs`):
1. `it_should_leave_the_pull_request_open_if_the_worktree_cannot_be_removed`: published task, open PR, `failing_removal`. Cancel fails `internal`; PR still `Open`; task unchanged; worktree still listed.
2. `it_should_remove_the_worktree_and_keep_the_task_if_the_pull_request_cannot_be_closed`: open PR with `failing_close`. Cancel fails `internal`; worktree gone, branch kept; task unchanged.
3. `it_should_finish_a_cancel_whose_pull_request_could_not_be_closed`: planning task, no worktree, open PR. Cancel succeeds; PR `Closed`; task `cancelled`.
4. `it_should_change_nothing_if_the_pull_request_cannot_be_looked_up`: `failing_lookup("HTTP 502: Bad Gateway")`. Cancel fails `internal`; task and worktree unchanged.
5. `it_should_fail_to_close_if_uncommitted_work_would_be_lost`: published task, merged PR, worktree with 3 uncommitted files. Close fails with the whole `{"error":…,"code":"work-would-be-lost"}` JSON; task `published`; worktree and branch remain.

Infrastructure tests: none (no adapter changes).
