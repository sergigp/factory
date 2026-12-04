## ADDED Requirements

### Requirement: Cancelling a task the scheduler drives
When a task is cancelled (`POST …/cancel`), the scheduler SHALL, before the cancel is made, let its run start no further agent, stop the session at work on it if there is one (see `agent-runs`, "Stopping one task's agent"), and wait up to 10 seconds for that session to end. Until the cancel has answered it SHALL start no run for the task, from the queue or by name. The stopped run SHALL record no `problem` and publish no `run-failed`.

#### Scenario: Cancel while the agent works
- **WHEN** the scheduler's agent is at work on `add-due-dates` and a client cancels it
- **THEN** the agent is stopped, the cancel answers with the task `cancelled`, and the scheduler status no longer lists `add-due-dates` as running nor queued
- **AND** no `run-failed` event is published and the task has no `problem`

#### Scenario: Cancel between two phases
- **WHEN** a run of `add-due-dates` is checking a gate (no session at work) and a client cancels it
- **THEN** the cancel goes on at once and the run starts no further agent for the task

#### Scenario: No restart during the cancel
- **WHEN** the stopped run ends before the cancel has recorded the task, and a pass is made or a client runs the task meanwhile
- **THEN** the pass starts no agent for it, and the run by name fails with `already-running`

#### Scenario: Cancel of a task the scheduler does not drive
- **WHEN** a client cancels a task no agent runs
- **THEN** nothing is stopped and the cancel behaves as without the scheduler

### Requirement: Cancel refused after its agent was stopped
When a cancel that stopped a session is refused (e.g. `work-would-be-lost`), the scheduler SHALL record for the task the problem "the agent was stopped for a cancel that was refused: <refusal message>", so it is not started from the queue again until the task changes, it or everything is resumed, or it is run by name (see "Tasks that cannot start").

#### Scenario: Refused for uncommitted work
- **WHEN** the agent of `add-due-dates` is at work, its worktree has 3 uncommitted files, and a client cancels it without `force`
- **THEN** the cancel fails with `work-would-be-lost`, the agent is stopped, the task stays in its phase
- **AND** its `problem` is "the agent was stopped for a cancel that was refused: the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force", and later passes start no agent for it

#### Scenario: Forced cancel after the refusal
- **WHEN** the same task is then cancelled with `force`
- **THEN** the task is `cancelled` and the worktree is removed with its files

#### Scenario: Refused cancel that stopped nothing
- **WHEN** a cancel of a task no agent runs is refused
- **THEN** no problem is recorded for the task
