# Spec Delta

## MODIFIED Requirements

### Requirement: Close a published task
`factory close <task>` SHALL move a task from `published` to `closed` with history event `closed` only when the task's pull request is merged and its worktree has no uncommitted files, and SHALL then remove its worktree and its branch. The phase SHALL be checked before the pull request, and the pull request before the worktree.

#### Scenario: Close after merge
- **WHEN** the task is `published` and its pull request is merged
- **THEN** the task is `closed`, waits on `nobody`, and its worktree and branch are gone

#### Scenario: Pull request not merged
- **WHEN** the pull request is open, closed unmerged, or missing
- **THEN** the command fails with code `pull-request-not-merged` and message `the pull request of '<slug>' is not merged; merge it first, or drop the task with \`factory cancel <slug>\``
- **AND** the task stays `published`

#### Scenario: Uncommitted work at close
- **WHEN** the pull request is merged and the worktree has 3 uncommitted files
- **THEN** the command fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit or delete them, then close again`
- **AND** the task stays `published` and its worktree and branch remain

#### Scenario: Close a task that is not published
- **WHEN** the task is in `building`
- **THEN** the command fails with code `illegal-move` and message `cannot close a task in building`

### Requirement: Cancel a task
`factory cancel <task> [--force]` SHALL move any non-terminal task, blocked or not, to `cancelled` with history event `cancelled`. For a task with a worktree it SHALL first refuse if uncommitted files would be lost unless `--force` and look up the task's pull request, changing nothing if either fails; then remove the worktree with whatever it holds, keeping the branch; then close the open pull request; then record the task. A `backlog` task SHALL be cancelled without touching git or GitHub.

#### Scenario: Cancel keeps the branch
- **WHEN** a human cancels a blocked task in `building` whose worktree is clean
- **THEN** the task is `cancelled`, not blocked, its worktree is removed and its branch is kept

#### Scenario: Uncommitted work
- **WHEN** the worktree has 3 uncommitted files and `--force` is not given
- **THEN** the command fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force`
- **AND** the task is unchanged

#### Scenario: Forced cancel
- **WHEN** the worktree has uncommitted files and `--force` is given
- **THEN** the task is cancelled and the files are discarded with the worktree

#### Scenario: Worktree already gone
- **WHEN** the task's worktree no longer exists
- **THEN** the task is cancelled

#### Scenario: Pull requests
- **WHEN** the task has an open pull request
- **THEN** cancelling closes it
- **AND** a merged pull request is left alone

#### Scenario: Worktree cannot be removed
- **WHEN** the task has an open pull request and removing its worktree fails
- **THEN** the command fails with code `internal`
- **AND** the task, its worktree and its pull request are unchanged

#### Scenario: Pull request cannot be closed
- **WHEN** removing the worktree succeeds and closing the open pull request fails
- **THEN** the command fails with code `internal`, the worktree is gone and the task stays in its phase
- **AND** running `factory cancel` again closes the pull request and cancels the task

#### Scenario: Cancel a closed task
- **WHEN** the task is `closed`
- **THEN** the command fails with code `illegal-move` and message `cannot cancel a task in closed`
