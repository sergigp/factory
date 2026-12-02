# Proposal

## Why

`factory cancel` closes the task's open pull request before it removes the worktree and records the task. When `git worktree remove --force` fails (a locked worktree, permissions, a git error), the pull request is already closed but the task stays live, and the scheduler can start its agent again. `factory close` fails with a generic `internal` when the worktree has uncommitted files, which a client cannot tell apart from a real fault.

## What Changes

- `cancel` does every check and lookup before it changes anything: the uncommitted-files check, then the pull request lookup. It then removes the worktree, then closes the open pull request, then records the task `cancelled`.
- A failure to remove the worktree leaves the task, the pull request and the worktree as they were.
- Only a failing `gh pr close` leaves a partial cancel (worktree removed, task still in its phase). Running `cancel` again completes it.
- `close` refuses a worktree with uncommitted files before it removes anything, with code `work-would-be-lost` instead of `internal`. The task stays `published` and the worktree and branch remain.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-lifecycle`: "Cancel a task" changes its order and says what a failed step leaves; "Close a published task" refuses uncommitted files with `work-would-be-lost`.
- `worktrees-and-pull-requests`: "Cancel removes the worktree and keeps the branch" changes its order and adds failure scenarios; "Close requires a merged pull request" adds the uncommitted-files refusal.

## Impact

- `crates/factory-core`: the cancel and close services, the task errors, wiring (close now reads the config for the base branch), the in-memory worktree and pull request fakes (they learn to fail).
- `crates/factory-cli`: cancel and close behaviour tests.
- HTTP API, CLI flags, desktop app and stored files: unchanged. `close` can now answer `work-would-be-lost`, which clients already show as a message.
- Docs that describe cancel's order (`docs/implementation-notes.md`, `docs/phases.md`, README): wording only, if they state the order.
