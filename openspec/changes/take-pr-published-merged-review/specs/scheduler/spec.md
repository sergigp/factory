## ADDED Requirements

### Requirement: Watching pull requests
On each pass over the queue, after starting what it can, the scheduler SHALL watch the pull request (see `pull-request-review`) of every task of every project in `review` or `merging`, blocked or not, that no run holds and whose last watch by this server is at least its project's `[review] poll_secs` old, one task at a time, without taking a place among the runs and whatever the scheduler is paused for. A watch that moves a task SHALL publish `changed` for it (and `waits-on-human` when its next move becomes a human's), and one that moves it to `revise` SHALL ask for another pass so its agent starts. A watch that fails SHALL be recorded as the task's problem, as a failed run is, and tried again at the next due watch. `run <task>` on a task in `review` or `merging` SHALL watch it at once (see `cli`).

#### Scenario: Due watch
- **WHEN** a task in review was last watched 61 seconds ago with `poll_secs = 60`, and a pass runs
- **THEN** its pull request is read once in that pass

#### Scenario: Not due yet
- **WHEN** a task in review was watched 10 seconds ago with `poll_secs = 60`, and a pass runs
- **THEN** its pull request is not read in that pass

#### Scenario: Comment sends it to an agent
- **WHEN** a watch moves a task to revise
- **THEN** `changed` is published for it and a revise agent starts on the next pass, taking a place among the runs

#### Scenario: Watch fails
- **WHEN** `gh` fails while watching a task in review
- **THEN** the task's `problem` is the failure and the task is unchanged

#### Scenario: Paused scheduler still watches
- **WHEN** the scheduler is paused for every project and a task in review is due
- **THEN** its pull request is watched, and if that moves it to revise no agent starts until the scheduler resumes
