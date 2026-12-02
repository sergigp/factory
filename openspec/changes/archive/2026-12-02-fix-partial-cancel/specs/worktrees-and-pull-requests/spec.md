# Spec Delta

## MODIFIED Requirements

### Requirement: Close requires a merged pull request
The system SHALL close a `published` task (see `task-lifecycle`) only when its pull request
is merged and its worktree has no uncommitted files, and SHALL then remove the worktree and
delete the branch before recording the task `closed`. Without a merged pull request (none,
open or closed), or with uncommitted files, the task, worktree and branch SHALL be left
untouched.

#### Scenario: Merged
- **WHEN** a published task's pull request is `MERGED` and its worktree is clean
- **THEN** the factory runs `git worktree remove <path>` (no force), `git worktree prune` and `git branch -D <slug>`
- **AND** the task is `closed` with no worktree and no branch

#### Scenario: Not merged
- **WHEN** a published task's pull request is `OPEN`, `CLOSED`, or absent
- **THEN** close fails with code `pull-request-not-merged` and message `the pull request of '<slug>' is not merged; merge it first, or drop the task with `factory cancel <slug>``
- **AND** the task stays published and the worktree remains

#### Scenario: Merged with uncommitted files
- **WHEN** a published task's pull request is `MERGED` and its worktree has 3 uncommitted files
- **THEN** close fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit or delete them, then close again`
- **AND** `git worktree remove` is not run, and the task stays published with its worktree and branch

#### Scenario: Worktree already gone
- **WHEN** the worktree folder was deleted by hand
- **THEN** close still prunes and deletes the branch, and the task is closed

### Requirement: Cancel removes the worktree and keeps the branch
When a task is cancelled from a phase that has a worktree, the system SHALL refuse if the
worktree has uncommitted files unless `--force` is given, and SHALL look up the task's pull
request, before changing anything. It SHALL then remove the worktree with
`git worktree remove --force <path>` and prune, keeping the branch, then close the pull
request with `gh pr close <url>` only if it is open, and only then record the task
`cancelled`. Cancelling a `backlog` task SHALL touch neither git nor `gh`.

#### Scenario: Cancel with open pull request
- **WHEN** a clean published task with an open pull request is cancelled
- **THEN** the pull request is closed, the worktree removed, and branch `<slug>` kept

#### Scenario: Uncommitted work
- **WHEN** a building task's worktree has 3 uncommitted files and cancel is run without `--force`
- **THEN** it fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force`
- **AND** the task, pull request and worktree are unchanged

#### Scenario: Forced
- **WHEN** the same cancel is run with `--force`
- **THEN** the worktree is removed with its uncommitted files and the task is cancelled

#### Scenario: Merged pull request left alone
- **WHEN** a published task whose pull request is merged is cancelled
- **THEN** `gh pr close` is not run

#### Scenario: Worktree already gone
- **WHEN** a planning task whose worktree folder is missing is cancelled
- **THEN** the task is cancelled

#### Scenario: Pull request lookup fails
- **WHEN** `gh pr view` fails with `HTTP 502: Bad Gateway` during a cancel
- **THEN** cancel fails with code `internal`
- **AND** the task, pull request and worktree are unchanged

#### Scenario: Worktree removal fails
- **WHEN** `git worktree remove --force <path>` fails during the cancel of a task with an open pull request
- **THEN** cancel fails with code `internal` and `gh pr close` is not run
- **AND** the task and its pull request are unchanged

#### Scenario: Pull request close fails
- **WHEN** the worktree is removed and `gh pr close <url>` then fails
- **THEN** cancel fails with code `internal`, and the task stays in its phase with no worktree
- **AND** a second cancel finds the worktree gone, closes the pull request and cancels the task
