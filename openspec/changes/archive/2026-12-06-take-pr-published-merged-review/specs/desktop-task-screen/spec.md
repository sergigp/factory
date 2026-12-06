## MODIFIED Requirements

### Requirement: Overview
For a task with no form in the Overview, it SHALL say where the task stands in one sentence, as the board's status line says it (see `desktop-board`), in a paragraph and not as a heading; then its latest 5 activity entries (see `desktop-task-activity`); then the findings table "Findings of verification · <n>" when the task has findings; then, for a task that has a pull request, "Comments on the pull request · <n>" (see "Comments panel"). It SHALL NOT show the plan or the questions, which have their tabs.

#### Scenario: Agent running
- **WHEN** an agent is building the task
- **THEN** the overview has no "Agent is building" heading; it says "Agent is building · <time>" and lists the latest activity, and the side's box says "Agent is building"

#### Scenario: Closed task
- **WHEN** a closed task is opened
- **THEN** the Overview's sentence starts with "Closed" and the latest activity starts with "You closed the task."

#### Scenario: Task with comments
- **WHEN** a task in revise has 2 comments
- **THEN** the overview shows "Comments on the pull request · 2" with both comments

### Requirement: History sentences
The app SHALL say each history event as a sentence, appending ": <note>" where shown as [note], and SHALL show an unknown event as "<event>[: note].".

#### Scenario: Human events
- **WHEN** the events are created, edited, started, approved, feedback, answered, decided, closed, cancelled
- **THEN** they read "Task added to the backlog.", "You edited the description.", "You started planning.", "You approved the plan[note].", "You sent the plan back[note].", "You answered[note].", "You decided[note].", "You closed the task.", "You cancelled the task."

#### Scenario: Agent and factory events
- **WHEN** the events are agent started, agent stalled, reported done, reported plan-gap, needs-human, gate failed, done, plan-gap
- **THEN** they read "An agent started <phase>.", "The agent ended with nothing to act on[note].", "The agent said it is done[note].", "The agent found a gap in the plan[note].", "Stopped for you[note].", "Checks failed[note].", "Moved to <Phase>[note].", "Back to <Phase> for a gap in the plan[note]."

#### Scenario: Review events
- **WHEN** the events are revise, rebased, round cap reached, route auto, route human, comment r12 done, ready to merge, merge postponed, merge failed, merged, merged outside, pull request closed
- **THEN** they read "Sent to revise[note].", "The factory rebased the branch[note].", "Too many revise rounds: stopped for you[note].", "Route: merges alone[note].", "Route: needs a person[note].", "Comment r12: done[note].", "Ready to merge[note].", "Merge put off[note].", "The merge failed[note].", "Merged[note].", "Merged outside the factory.", "The pull request was closed."

### Requirement: Moves beside the task
The side SHALL say, under the phase, what the task waits for in a box, amber only when the next move is the human's:
- in the backlog, "Your move" with "Start planning" (staying on the task), disabled with the project's missing items listed under it while the project is not ready;
- with no agent running and a ready project, "No agent is running", the task's `problem` when it has one, and "Start agent", which asks the factory to run the task now;
- with no agent running in a project that is not ready, "The project is not ready", the project's missing items, and no "Start agent";
- in review, "In review", the status line's sentence, and "Open pull request" and "Check now", which asks the factory to run the task (watching its pull request at once), neutral; waiting for approval, "Your move", "The pull request is green and needs a person's approval.", "Approve" and "Open pull request", amber;
- in merging, "Merging", neutral; blocked in merging, "Your move", the blocked reason and "Close if merged", which asks the factory to close the task, a refusal coded `pull-request-not-merged` shown as a passing notice and any other in the banner;
- queued, "Waiting for an agent" and "<i> of <n> in the queue. An agent starts on it when one is free.", neutral;
- paused, "Waiting for the scheduler" and "The scheduler is paused: no agent starts until it resumes.", neutral;
- limited, "Waiting for the usage limit" and "No agent starts until the Claude usage limit resets at <time>." (the time as the app's clock times say it), neutral;
- with an agent at work, "Agent is planning|building|verifying|opening the pull request|revising the pull request" (by phase) and "This page updates when the agent is done.", in the agent's blue.

#### Scenario: Start agent
- **WHEN** the user clicks "Start agent" on an idle task
- **THEN** the factory is asked to run the task; a refusal goes to the banner

#### Scenario: Idle with a problem
- **WHEN** an idle task's `problem` is "task 'a-nowhere' has no worktree to work in"
- **THEN** the side shows "No agent is running", that problem, and "Start agent", in the amber box

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` is opened and `yarrtube` declares no playbooks
- **THEN** the side shows "The project is not ready" and the 5 missing playbooks, and no "Start agent" button

#### Scenario: Start planning while not ready
- **WHEN** a backlog task is opened in a project that is not ready
- **THEN** "Start planning" is disabled and the missing items are listed under it

#### Scenario: Queued
- **WHEN** a building task second of two in the scheduler's queue is opened
- **THEN** the side's box reads "Waiting for an agent" and "2 of 2 in the queue. An agent starts on it when one is free." in the neutral style, not amber

#### Scenario: Agent at work
- **WHEN** a task an agent is building is opened
- **THEN** the side's box reads "Agent is building" and "This page updates when the agent is done." in the agent's blue style

#### Scenario: Approve from the task screen
- **WHEN** the user clicks "Approve" on a task in review waiting for approval
- **THEN** the factory is asked to approve the task (`POST …/approve`); a refusal goes to the banner

#### Scenario: Check now
- **WHEN** the user clicks "Check now" on a task in review
- **THEN** the factory is asked to run the task

## ADDED Requirements

### Requirement: Route beside the task
For a task with a `route`, the side SHALL show a "Route" section under the phase: "Merges alone" or "Needs a person", "(set by you)" when a person set it, the route's reasons as a list, and its complexity when reported ("Complexity: <level>"). It SHALL offer "Needs a person" when the route is `auto` and "Can merge alone" when it is `human`, each asking the factory to set the route (`POST …/route` with `{route}`), disabled while it asks; a refusal coded `human-route-required` SHALL be shown as a passing notice with its message, any other in the banner.

#### Scenario: Human route with reasons
- **WHEN** a task in review has route `human` for `touches migrations/0003_due.sql (migrations/**)` and complexity `medium`
- **THEN** the side's "Route" section reads "Needs a person", that reason, "Complexity: medium", and offers "Can merge alone"

#### Scenario: Force a person
- **WHEN** the user clicks "Needs a person" on a task whose route is `auto`
- **THEN** the app posts `{"route": "human"}` to the task's `route`, and the section reads "Needs a person (set by you)" once the task updates

#### Scenario: Auto refused
- **WHEN** the user clicks "Can merge alone" and the factory refuses with `human-route-required` "the route stays human: touches migrations/0003_due.sql (migrations/**)"
- **THEN** that message is shown as a passing notice and no refusal banner appears

#### Scenario: No route yet
- **WHEN** a task in building is opened
- **THEN** the side shows no "Route" section

### Requirement: Comments panel
The comments of a task's pull request (`GET …/comments`) SHALL be listed oldest first, each with its author, a "bot" tag for a bot, its file and line when inline, its text, and its outcome: "Waiting for the agent" with no outcome, or "Done", "Question <id>", "Follow-up <slug>" or "Finding <id>" with the outcome's note. A follow-up SHALL link to its backlog task's screen.

#### Scenario: Comments with outcomes
- **WHEN** a task has `r12` by alice on `src/todo.rs:42` done with note "renamed", `c7` by `coderabbit` (bot) as follow-up `export-todos-csv`, and `c8` by bob with no outcome
- **THEN** the panel lists "alice", "src/todo.rs:42", the text and "Done: renamed"; "coderabbit" with a "bot" tag and "Follow-up export-todos-csv" linking to that task; "bob" and "Waiting for the agent"
