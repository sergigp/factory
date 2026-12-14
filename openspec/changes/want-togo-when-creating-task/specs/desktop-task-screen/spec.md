## ADDED Requirements

### Requirement: Auto build beside the task
For a task with `auto_build` true in backlog or planning, the side SHALL show, under the phase badge and status, "Auto build · builds once the plan is ready, without your approval". In any other phase, or with `auto_build` false, it SHALL show nothing of it.

#### Scenario: Backlog task with auto build
- **WHEN** a backlog task with `auto_build` true is opened
- **THEN** the side reads "Auto build · builds once the plan is ready, without your approval" under its status

#### Scenario: Building
- **WHEN** that task is in building
- **THEN** the side has no "Auto build" line

#### Scenario: Without auto build
- **WHEN** a planning task with `auto_build` false is opened
- **THEN** the side has no "Auto build" line

## MODIFIED Requirements

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."

#### Scenario: Auto build event
- **WHEN** the event is auto build, from planning to building
- **THEN** it reads "The plan went to building without approval (auto build)[note]."

#### Scenario: Review events
- **WHEN** the events are revise, rebased, round cap reached, route auto, route human, comment r12 done, ready to merge, merge postponed, merge failed, merged, merged outside, pull request closed
- **THEN** they read "Sent to revise[note].", "The factory rebased the branch[note].", "Too many revise rounds: stopped for you[note].", "Route: merges alone[note].", "Route: needs a person[note].", "Comment r12: done[note].", "Ready to merge[note].", "Merge put off[note].", "The merge failed[note].", "Merged[note].", "Merged outside the factory.", "The pull request was closed."

### Requirement: When you will be asked
Under the Agent running card's log box the screen SHALL say, by phase: planning "You'll be asked if the planner has questions, then to approve the plan.", or, for a task with `auto_build`, "You'll be asked only if the planner has questions: building starts by itself."; building "You'll be asked only if the build gets stuck."; verification "You'll be asked only if a finding needs your call." followed by " So far: <n> finding(s)." when the task has findings; publishing "You'll be asked to approve the pull request if it needs a person."; revise "You'll be asked only if a review comment needs your answer.".

#### Scenario: Verification with findings
- **WHEN** a verification agent runs on a task with 3 findings
- **THEN** the card ends with "You'll be asked only if a finding needs your call. So far: 3 findings."

#### Scenario: Planning an auto-build task
- **WHEN** a planning agent runs on a task with `auto_build` true
- **THEN** the card ends with "You'll be asked only if the planner has questions: building starts by itself."

#### Scenario: Planning a task without auto build
- **WHEN** a planning agent runs on a task with `auto_build` false
- **THEN** the card ends with "You'll be asked if the planner has questions, then to approve the plan."
