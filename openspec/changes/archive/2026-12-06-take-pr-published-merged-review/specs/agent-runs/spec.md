## MODIFIED Requirements

### Requirement: Phases with an agent
An agent SHALL work only in `planning`, `building`, `verification`, `publishing` and `revise`.
No other phase SHALL have instructions or a playbook.

#### Scenario: Instructions in a phase without an agent
- **WHEN** the instructions of a task in `ready-to-build` are asked for
- **THEN** it fails with code `no-agent-works` and message "no agent works in ready-to-build: there is nothing to run"

#### Scenario: Instructions in review
- **WHEN** the instructions of a task in `review` are asked for
- **THEN** it fails with code `no-agent-works` and message "no agent works in review: there is nothing to run"

### Requirement: Phase instructions
The `instructions` query SHALL return a brief naming the task and its worktree, a blank
line, then, in `revise`, the round's reasons and comments (see `pull-request-review`),
then the factory's built-in skill for the task's current phase (`factory-plan`,
`factory-build`, `factory-verify`, `factory-publish` or `factory-revise`) without its
frontmatter. It SHALL NOT depend on whether the task is blocked and SHALL NOT include the
playbook's text. The text form SHALL end in exactly one newline.

#### Scenario: Brief
- **WHEN** the instructions of `add-due-dates` in `building` with worktree `/worktrees/add-due-dates` are asked for
- **THEN** the first line is "You do the building phase of the factory task `add-due-dates`. Nobody is present: never ask anything in the conversation and never stop to wait for an answer. Follow the instructions below exactly, and end by reporting the outcome to the factory."
- **AND** lines 3 to 6 are "Task: add-due-dates", "Worktree: /worktrees/add-due-dates", "" and "# Factory: building"

#### Scenario: Task without a worktree
- **WHEN** the task has no worktree
- **THEN** the brief says "Worktree: (none)"

#### Scenario: Revise skill
- **WHEN** the instructions of a task in `revise` are asked for
- **THEN** they hold the round's reasons and comments, then "# Factory: revise", the skill that tells the agent to answer each comment with `factory comment … --reply`, never to merge, approve or dismiss a review, and to end with `factory report <task> done --complexity …` or `needs-human`

### Requirement: Running a task
Running a task SHALL, while the task's next move is an agent's, start a fresh agent for
its current phase, wait for it, act on what it left, and continue with the next phase.
While the task waits on its pull request (`review`, `merging`), it SHALL watch the pull
request once (see `pull-request-review`) and go on only if that moved the task to a phase
where an agent works. It SHALL stop without error when the task waits on a human or on
nobody, when a watch leaves it waiting on its pull request, or before a phase when its
caller declines to continue, and SHALL return each phase run (phase, session end, log
path) and the final task.

#### Scenario: Drive to the pull request
- **WHEN** a task in `building` is run, each agent reports done, each gate passes, and the first watch finds CI still running
- **THEN** agents run for `building`, `verification` and `publishing` in order and the run ends with the task in `review`, waiting on `pull-request`

#### Scenario: Review sends it to revise
- **WHEN** a task in `review` is run and its pull request has a comment waiting for an outcome
- **THEN** the task moves to `revise`, a revise agent runs, and after it reports done the task is back in `review`

#### Scenario: Stop where a human decides
- **WHEN** a task in `planning` is run and its agent reports done
- **THEN** the run ends with the task in `ready-to-build` after one phase

#### Scenario: Not an agent's move
- **WHEN** a task in `ready-to-build` is run
- **THEN** no agent starts, no readiness check is made and the task is returned unchanged

#### Scenario: Missing task
- **WHEN** a task that does not exist is run
- **THEN** it fails with code `not-found` ("task '<slug>' not found")

### Requirement: Acting on what the agent left
The system SHALL record `agent started` in the task's history before each agent starts.
After the session it SHALL leave the task as is when it left the phase, is blocked, or
gained history entries; act on a reported outcome as `advance` does (see `phase-gates`);
leave the task unchanged, counting no round, when the session hit the usage limit;
otherwise record `agent stalled`, which counts as a round (see `phase-gates`).

#### Scenario: Agent ends without reporting
- **WHEN** a publishing agent times out without reporting
- **THEN** the task records `agent stalled` with "the agent ran out of time and was stopped without reporting an outcome; its log is <log path>"

#### Scenario: Leftover report
- **WHEN** a task in `publishing` has a reported `done` outcome nobody acted on and is run
- **THEN** it advances to `review` with no agent started, and that phase run has no session end and no log

#### Scenario: Agent hits the usage limit without reporting
- **WHEN** a planning agent of a task with `failed_gates` 2 and round cap 2 ends having hit the usage limit without reporting
- **THEN** the task keeps `failed_gates` 2, is not blocked, has no `agent stalled` entry, and still waits on an agent
