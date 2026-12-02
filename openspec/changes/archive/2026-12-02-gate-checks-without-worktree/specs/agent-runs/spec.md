## MODIFIED Requirements

### Requirement: Agent process
The agent SHALL run with the task's worktree as working directory, stdin closed, stdout
and stderr both appended to the session's log, in a process group of its own. A task
without a worktree SHALL fail the run with "task '<slug>' has no worktree to work in". A
program that cannot be started SHALL fail the run with "could not start the agent with
`<command>` in <worktree>". A task whose worktree folder does not exist SHALL NOT start
an agent: the run SHALL block the task in its phase with reason `the task's worktree is
missing` and history event `worktree missing`, and end.

#### Scenario: Output goes to the log
- **WHEN** the agent prints to stdout and stderr
- **THEN** both appear in the session's log and nothing is read from the terminal

#### Scenario: Worktree missing
- **WHEN** the server runs a task in `planning` with `done` reported, the planning check `a plan exists` declared, and its worktree folder removed
- **THEN** the gate fails on `a plan exists` with `failed_gates` 1, no agent is started, and the task ends blocked in `planning` with `the task's worktree is missing`, waiting on `human`
