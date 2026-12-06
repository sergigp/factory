# desktop-board-sections Specification

## Purpose
The sections of the board, ordered by what needs the human: which task of the project on screen goes in which section, and what each section's cards and rows show and offer.

## Requirements

### Requirement: Board sections
The board SHALL show, in this order, the sections "Needs you", "Running", "Pull requests", "Queue", "Not started" and "Done today", each a region named by its title, with a header holding the title and a muted hint. A section with no task SHALL NOT be shown. Each task of the project SHALL be in at most one section.

#### Scenario: Order
- **WHEN** the project has a task for every section
- **THEN** the board shows Needs you, Running, Pull requests, Queue, Not started and Done today, in that order, with the hints "nothing moves until you act", "<n> of <max> agent slots busy", "the factory watches CI and reviews · no agent slot used", "waiting for a free agent slot · drag to change the order", "backlog" and "closed today"

#### Scenario: Empty section
- **WHEN** no task of the project is in review or merging
- **THEN** no "Pull requests" region is shown

### Requirement: Which section a task goes in
A task SHALL go in the first section that takes it: closed or cancelled with its last update today (local day) → Done today, earlier → none; agent running → Running; backlog → Not started; `waits_on` "human" → Needs you; `waits_on` "pull-request" → Pull requests; in the scheduler's queue → Queue; any other (no agent, not queued, or the project not ready) → Needs you.

#### Scenario: Revise at work and waiting
- **WHEN** one task in revise has its agent running and another in revise waits in the scheduler's queue
- **THEN** the first is in Running and the second in Queue

#### Scenario: Review waiting for approval
- **WHEN** a task in review waits for `approval` (`waits_on` "human")
- **THEN** it is in Needs you, not in Pull requests

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it and the scheduler's queue does not list it
- **THEN** it is in Needs you

#### Scenario: Closed yesterday
- **WHEN** a task was closed yesterday
- **THEN** it is in no section

### Requirement: Task titles on the board
Every card and row SHALL show the task's "#<number>" (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";", as a button in regular weight that opens the task screen, clamped to 2 lines, with the full description as its tooltip. A task without a title whose `title_pending` is true SHALL instead show a spinner and "Naming the task…", with no action.

#### Scenario: Title being made
- **WHEN** a backlog task has no title and `title_pending` true
- **THEN** its row in Not started shows "Naming the task…" and no "Plan" button

#### Scenario: Trailing punctuation
- **WHEN** a task with no title, number 7, is described "Add a --due flag to the add command, and:"
- **THEN** its title button reads "#7 Add a --due flag to the add command, and"

#### Scenario: Number in every section
- **WHEN** task number 53 titled "Board redesign" is in Needs you, Running, Pull requests, Queue, Not started or Done today
- **THEN** its title button reads "#53 Board redesign" and opens its task screen

#### Scenario: Task without a number
- **WHEN** a task's `number` is null
- **THEN** its title button reads its title alone

### Requirement: Phase badge
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own colours, including Review, Revise and Merging.

#### Scenario: Badge
- **WHEN** a task in merging is in Pull requests
- **THEN** its row shows a "Merging" badge

### Requirement: Needs you cards
Needs you SHALL show one card per task, in the order the factory lists them, with the phase badge, the title, one line saying why and since when ("<why> · waiting <elapsed since its last update>"), its main action and at most one secondary action, by its need, first match wins as in "What a task waits for".

#### Scenario: Questions
- **WHEN** a planning task is blocked with 5 open questions and was last updated 5 minutes ago
- **THEN** its card reads "5 questions from the planner · waiting 5 min" and offers "Answer 5 questions", which opens the task screen

#### Scenario: Findings
- **WHEN** a verification task is blocked with 2 findings awaiting decision
- **THEN** its card reads "2 findings to decide · waiting <t>" and offers "Decide 2 findings", which opens the task screen

#### Scenario: Plan gap
- **WHEN** a planning task is blocked by a plan gap from verification
- **THEN** its card reads "Sent back from Verification: the plan must change · waiting <t>" and offers "Decide", which opens the task screen

#### Scenario: Ready to build
- **WHEN** a task is ready to build
- **THEN** its card reads "The plan waits for your approval · waiting <t>" and offers "Build", which asks the factory to build it, and "Review plan", which opens the task screen

#### Scenario: Review waiting for approval
- **WHEN** a task in review waits for approval and its pull request is `https://github.com/o/r/pull/42`
- **THEN** its card reads "Pull request #42 waits for your approval · waiting <t>" and offers "Approve and merge", which asks the factory to approve it, and "Open PR #42 ↗", which opens the pull request outside the app

#### Scenario: Idle agent
- **WHEN** a building task is not blocked, no agent runs for it, it is not queued and the project is ready
- **THEN** its card reads "No agent is running · waiting <t>" and offers "Start agent", which asks the factory to run it

#### Scenario: Project not ready
- **WHEN** a planning task's project is not ready and no agent runs for it
- **THEN** its card reads "No agent starts until the project is ready · waiting <t>" and offers no action

#### Scenario: Move refused
- **WHEN** the factory refuses "Build", "Approve and merge", "Start agent" or "Retry"
- **THEN** the refusal banner shows the factory's message

### Requirement: Approve and merge feedback
"Approve and merge" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with a notice that the merge waits for the next check: an approval only posts `/approve`. A refused approval SHALL leave the button enabled.

#### Scenario: Approved
- **WHEN** the user clicks "Approve and merge" and the factory accepts
- **THEN** the button reads "Approved, merging soon" and is disabled, and the notice "Approved. The factory merges it at its next check of the pull request, within a minute." is shown

#### Scenario: Refused
- **WHEN** the user clicks "Approve and merge" and the factory refuses
- **THEN** the refusal banner shows the factory's message and "Approve and merge" is enabled

### Requirement: Approvals remembered
An approval SHALL be remembered in memory for the task as last updated (its `updated_at`), and shared by the board's "Approve and merge" and the task screen's "Approve". A reload SHALL forget it.

#### Scenario: Task changed since
- **WHEN** a task approved from the board is updated again and still waits for approval
- **THEN** "Approve and merge" is enabled

### Requirement: Failed runs in Needs you
A Needs you card whose task is blocked without questions, findings or a plan gap SHALL be styled as a failure (red edge and red text), read "<blocked reason>[ (failed check: <checks>)] · gave up <ago>", and offer "See what failed", which opens the task screen, and "Retry", which resumes the task with nothing answered so the factory runs its agent again.

#### Scenario: Stuck build
- **WHEN** a building task is blocked "building failed its checks 3 times", its failed checks are "lint" and it was last updated 20 minutes ago
- **THEN** its card, styled as a failure, reads "building failed its checks 3 times (failed check: lint) · gave up 20 min ago" and offers "See what failed" and "Retry"

#### Scenario: Retry
- **WHEN** the user clicks "Retry" on that card
- **THEN** the app sends the task an answer with no question, no finding and no comment

### Requirement: Long waits in Needs you
A Needs you card SHALL show the warning "Waiting longer than usual" when its task has waited since its last update longer than its phase's usual wait: 4 h in planning, 24 h in ready to build and review, 8 h in every other phase.

#### Scenario: Plan waiting two days
- **WHEN** a task has been ready to build for 2 days
- **THEN** its card shows "Waiting longer than usual"

#### Scenario: Fresh questions
- **WHEN** a planning task has waited on questions for 1 hour
- **THEN** its card shows no warning

### Requirement: Other projects waiting
For each other project with tasks that would be in its Needs you, the board SHALL show a button "<n> waiting in <project>" that switches to that project: in the Needs you header, or alone in place of Needs you when no task of the project on screen needs the human. With no task needing the human in any project, nothing SHALL be shown for Needs you.

#### Scenario: Elsewhere only
- **WHEN** no task of `todo-cli` needs the human, `yarrtube` has 1 that does and the user is on `todo-cli`
- **THEN** the board shows only "1 waiting in yarrtube", which switches to `yarrtube`, and no "Needs you" heading

### Requirement: Running cards
Running SHALL show one card per task, two per row, each with a top edge in its phase's colour, the phase badge, its progress ("plan task <i> of <n>" while building with a known plan progress, i being done + 1 capped at n; otherwise "round <failed gates + 1>"), "agent running" with a green dot, the time since its agent started (left out when not known), the title, the live tail in the dark log box, and "Open task" and "Full log".

#### Scenario: Building
- **WHEN** an agent has built a task for 21 minutes with plan progress 5 of 10
- **THEN** its card reads "plan task 6 of 10", "agent running", "21 min" and the title

#### Scenario: Planning
- **WHEN** an agent plans a task with no failed gates
- **THEN** its card reads "round 1"

#### Scenario: Full log
- **WHEN** the user clicks "Full log" on a card whose `current_log` is L
- **THEN** the log dialog opens on L

#### Scenario: Slots busy
- **WHEN** the scheduler runs 2 tasks across every project and starts at most 3 agents
- **THEN** the Running hint reads "2 of 3 agent slots busy"

### Requirement: Pull request rows
Pull requests SHALL show one row per task with the phase badge, the title, a line saying what the factory waits for, the CI checks summary ("✓ <passed>", "<n> running", "<n> failed", each left out at 0), the review state ("no review yet", "approved" or "changes requested"), a "PR #<n> ↗" link opening the pull request outside the app, and the time since its last update.

#### Scenario: Waiting for CI
- **WHEN** a task in review waits for checks, 2 checks passed, 1 is pending and nobody reviewed
- **THEN** its row reads "watching for CI and review comments", "✓ 2", "1 running", "no review yet" and "PR #48 ↗"

#### Scenario: Merging
- **WHEN** a task is merging with 3 checks passed and an approved review
- **THEN** its row reads "merges when CI is green", "✓ 3" and "approved"

#### Scenario: Status not read yet
- **WHEN** a task in review has no `pull_request_status`
- **THEN** its row shows no checks summary and no review state

### Requirement: Queue rows
Queue SHALL show this project's tasks of the scheduler's queue in its order, each numbered by its place (from 1) in the whole queue across every project, with the phase badge, the title, a note ("paused", "not started: <problem>") when there is one, and the time since `waiting_since`. Its header SHALL offer "Whole queue", which opens the Queue dialog.

#### Scenario: Numbering across projects
- **WHEN** the queue is `todo-cli/a`, `yarrtube/x`, `todo-cli/b`
- **THEN** the Queue section of `todo-cli` lists "1 … a" and "3 … b"

#### Scenario: Whole queue
- **WHEN** the user clicks "Whole queue"
- **THEN** the Queue dialog opens

### Requirement: Reorder the queue from the board
Each Queue row SHALL be draggable onto another, showing a drop line where it would land while dragged over; dropping it SHALL ask the factory to move it to that row's place in the whole queue. Each row SHALL offer "Move <task> up" and "Move <task> down", moving it to the place of the previous or next row of the section; the first row's up and the last row's down SHALL be disabled. A refused move SHALL go to the refusal banner.

#### Scenario: Drag up
- **WHEN** the queue is `todo-cli/a`, `yarrtube/x`, `todo-cli/b` and the user drags `b` onto `a`
- **THEN** the app asks the factory to move `b` to position 0

#### Scenario: Down past another project's task
- **WHEN** the queue is `todo-cli/a`, `yarrtube/x`, `todo-cli/b` and the user clicks "Move a down"
- **THEN** the app asks the factory to move `a` to position 2

#### Scenario: Drop line
- **WHEN** the user drags a row over another
- **THEN** a drop line is shown at that row until the drop or the drag ends

### Requirement: Not started rows
Not started SHALL show one row per backlog task, latest update first, with the phase badge, the title, "Added <ago>" and a "Plan" button that asks the factory to plan it, disabled with the title "The project is not ready" while its project is not ready.

#### Scenario: Plan
- **WHEN** the user clicks "Plan" on a backlog row
- **THEN** the app asks the factory to plan the task

#### Scenario: Not ready
- **WHEN** the project is not ready
- **THEN** every "Plan" button is disabled and sends nothing

### Requirement: Done today rows
Done today SHALL show one row per task closed or cancelled today, latest first, with the phase badge, the title, its pull request when it has one ("merged · PR #<n> ↗" for a closed task whose `pull_request_status.state` is `merged`, "PR #<n> ↗" otherwise), and the time of day it ended. It SHALL NOT repeat what the badge says ("closed", "cancelled").

#### Scenario: Merged and cancelled
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and one was cancelled at 09:12 today
- **THEN** Done today lists the first with a "Closed" badge, "merged · PR #41 ↗" and "11:30", then the second with a "Cancelled" badge and "09:12" only

#### Scenario: Closed without a merge
- **WHEN** a task closed today has pull request #53 whose `pull_request_status.state` is `closed`, or has no `pull_request_status`
- **THEN** its row says "PR #53 ↗", never "merged" nor "✓ closed"

### Requirement: Pull request links
Every pull request reference on the board and the task screen ("PR #<n> ↗") SHALL be a link (role `link`, name "PR #<n> ↗", `href` the pull request's URL) that opens the pull request outside the app, the way the app opens other outside links; a failure to open it SHALL be said as a notice.

#### Scenario: Open from Done today
- **WHEN** the user clicks "PR #53 ↗" in Done today
- **THEN** the app asks to open the task's `pull_request_url` outside the app

### Requirement: Done today points to the archive
Done today's header SHALL read "Done today" with the hint "older tasks are in the archive". The board SHALL never show an archived task: the factory leaves them out of the board (see `task-lifecycle`).

#### Scenario: Header
- **WHEN** a task was closed today
- **THEN** Done today's header reads "Done today" and "older tasks are in the archive"

#### Scenario: Cancelled last week
- **WHEN** a task was cancelled last week
- **THEN** no section of the board shows it
