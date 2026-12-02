# Proposal

## Why

An audit of `openspec/specs` against the code found one requirement the code never met, and specs that describe old behaviour. On the task screen, "Start planning" is never disabled when the project is not ready. Other specs predate later changes: project readiness, the missing-worktree block, the `gh` login timeout, the `logs/agents/` path and the `~` rules. Two refusal orders and the agent server address differ from the code. In those cases the code is right and the spec is not.

## What Changes

- On the task screen, "Start planning" on a backlog task is disabled while the project is not ready, and the project's missing items are listed under it. `desktop-task-screen` already requires this; only the code changes.
- `server-runtime`: agents get the first address the server listens on that this machine reaches, in listen order. That is a loopback address as is, or an unspecified address mapped to loopback; with neither, the first address. This matches the code.
- `questions`: malformed ids and unknown decision words fail with `invalid-input` before `not-blocked`. A call with no decision on a task that is not blocked fails with `decisions-pending` while findings wait for a decision. This matches the code.
- Spec text that is out of date (no behaviour change):
  - `cli`: `projects --json` has `readiness`; the task view has a `problem:` line.
  - `task-lifecycle`: a missing worktree blocks a task; `worktree missing` is a history event.
  - `project-setup`: agent logs are in `logs/agents/`, the timeline log is `logs/factory.jsonl`, and the Purpose no longer mentions overrides.
  - `project-readiness`: the `gh` item covers a login that cannot be checked or does not answer in time.
  - `worktrees-and-pull-requests`: the `~` rules are the same as in `project-setup`.
  - `task-timeline`: a session line has no duration when none was recorded.
  - `test-suites`: the "no suite selected" message is two lines.

## Capabilities

### New Capabilities

### Modified Capabilities
- `server-runtime`: "Server address given to agents" picks the first address reachable from this machine, in listen order.
- `questions`: "Answering a task that is not blocked" checks input validity and waiting findings before `not-blocked`.
- `cli`: "Success output" lists `readiness` in `projects --json`; "Task view text" lists `problem:`.
- `task-lifecycle`: "Blocked state" and "History" include the missing worktree.
- `project-setup`: "Factory home" gives the current log paths.
- `project-readiness`: "What readiness checks" covers every `gh` login failure.
- `worktrees-and-pull-requests`: "Worktree location" uses the `~` rules of `project-setup`.
- `task-timeline`: "Timeline text form" omits a missing duration.
- `test-suites`: "Argument errors and help" prints the message on two lines.

## Impact

- `apps/desktop`: the task screen's side panel (`TaskAside`) and its test. No API change.
- `openspec/specs`: the deltas above, plus the `project-setup` Purpose line, which a delta cannot change. It is edited by hand.
- No Rust code, HTTP API, CLI output or stored file changes.
