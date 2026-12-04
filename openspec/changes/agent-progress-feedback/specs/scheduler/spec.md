## MODIFIED Requirements

### Requirement: Tasks that cannot start
When a run picked from the queue fails (preflight or error), the scheduler SHALL record the error message as the task's `problem`, keep the task queued with it, publish `run-failed` for it (see `live-events`), and go on with the other tasks. It SHALL NOT start that task from the queue again until the task changes, its project or everything is resumed, or it is run by name. No problem SHALL be recorded when the task was already running elsewhere, the server was stopping, or the run failed because its project is not ready: the project's readiness decides when the task is started again, and the task shows the `project-not-ready` message as its `problem` meanwhile (see `task-lifecycle`).

#### Scenario: Task without a worktree in the queue
- **WHEN** `a-nowhere` (no worktree) and `b-next` wait and `max_agents` is 1
- **THEN** `b-next` is started and `a-nowhere` is listed with problem "task 'a-nowhere' has no worktree to work in"
- **AND** further passes, even after other tasks change, do not try `a-nowhere` again

#### Scenario: Failing task changes
- **WHEN** a task with a problem is changed
- **THEN** the next pass starts it again

#### Scenario: Resume retries failing tasks
- **WHEN** a task with a problem is fixed and the scheduler or its project is resumed
- **THEN** the task is started again

#### Scenario: Project stops being ready during a pass
- **WHEN** a pass started a run and the run's preflight then finds the project not ready
- **THEN** no problem is recorded for the task and no `run-failed` is published, and it is started by the first pass that finds the project ready
