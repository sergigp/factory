## MODIFIED Requirements

### Requirement: Cancel a task
`factory cancel <task> [--force]` SHALL move any non-terminal task, blocked or not, to `cancelled` with history event `cancelled`. When an agent of the server is at work on the task, the cancel SHALL first stop it (see `agent-runs`, "Stopping one task's agent", and `scheduler`, "Cancelling a task the scheduler drives"). For a task with a worktree it SHALL then refuse if uncommitted files would be lost unless `--force` and look up the task's pull request, changing nothing in the task if either fails; then remove the worktree with whatever it holds, keeping the branch; then close the open pull request; then record the task. A `backlog` task SHALL be cancelled without touching git or GitHub.

#### Scenario: Cancel keeps the branch
- **WHEN** a human cancels a blocked task in `building` whose worktree is clean
- **THEN** the task is `cancelled`, not blocked, its worktree is removed and its branch is kept

#### Scenario: Cancel while an agent is at work
- **WHEN** a human cancels a task in `planning` whose agent is at work and whose worktree is clean
- **THEN** the agent and every process of its group are stopped before the worktree is removed
- **AND** the task is `cancelled` with no `agent stalled` entry in its history, and its `agent_running` is false once the run has ended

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
