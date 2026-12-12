# desktop-board-sections Specification

## Purpose
The sections of the board, ordered by what needs the human: which task of the project on screen goes in which section, and what each section's cards and rows show and offer.

## Requirements

### Requirement: Board sections
The board SHALL show, in this order, the sections "Needs you", "Running", "Pull requests", "Queue", "Not started" and "Done recently", each a region named by its title, with a header holding the title and a muted hint ("Done recently" has none). A section with no task SHALL NOT be shown. Each task of the project SHALL be in at most one section.

#### Scenario: Order
- **WHEN** the project has a task for every section
- **THEN** the board shows Needs you, Running, Pull requests, Queue, Not started and Done recently, in that order, with the hints "nothing moves until you act", "<n> of <max> agent slots busy", "the factory watches CI and reviews · no agent slot used", "waiting for a free agent slot · drag to change the order", "backlog" and no hint for Done recently

#### Scenario: Empty section
- **WHEN** no task of the project is in review or merging
- **THEN** no "Pull requests" region is shown

### Requirement: Which section a task goes in
A task SHALL go in the first section that takes it: closed or cancelled with its last update at or after the local midnight 6 days before today (today or the 6 days before) → Done recently, earlier → none; agent running → Running; backlog → Not started; `waits_on` "human" → Needs you; `waits_on` "pull-request" → Pull requests; in the scheduler's queue → Queue; any other (no agent, not queued, or the project not ready) → Needs you.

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
- **THEN** it is in Done recently

#### Scenario: Closed 2 days ago
- **WHEN** on Friday a task was closed on Wednesday
- **THEN** it is in Done recently

#### Scenario: Closed 3 days ago
- **WHEN** on Friday a task was closed on Tuesday at 23:59
- **THEN** it is in Done recently

#### Scenario: Closed 6 days ago
- **WHEN** on Friday a task was closed on the Saturday before at 00:05
- **THEN** it is in Done recently

#### Scenario: Closed 7 days ago
- **WHEN** on Friday a task was closed on the Friday before at 23:59
- **THEN** it is in no section

### Requirement: Task titles on the board
Every card and row SHALL show the task's "#<number>" in muted text (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";", as a button in regular weight that opens the task screen, clamped to 2 lines, with the full description as its tooltip. A task without a title whose `title_pending` is true SHALL instead show a spinner and "Naming the task…", with no action.

#### Scenario: Title being made
- **WHEN** a backlog task has no title and `title_pending` true
- **THEN** its row in Not started shows "Naming the task…" and no "Plan" button

#### Scenario: Trailing punctuation
- **WHEN** a task with no title, number 7, is described "Add a --due flag to the add command, and:"
- **THEN** its title button reads "#7 Add a --due flag to the add command, and"

#### Scenario: Number in every section
- **WHEN** task number 53 titled "Board redesign" is in Needs you, Running, Pull requests, Queue, Not started or Done recently
- **THEN** its title button reads "#53 Board redesign", "#53" in muted text, and opens its task screen

#### Scenario: Task without a number
- **WHEN** a task's `number` is null
- **THEN** its title button reads its title alone

### Requirement: Phase badge
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own text and ground colours, including Review, Revise and Merging; no two phases SHALL share a ground. Everywhere in the app (board, Archive, task screen) a badge SHALL have no dot and be as wide as its text: 20px tall, 0 8px padding, 11px text in weight 600, radius 4. In a row, the badge SHALL come first, after the queue's handle and place, left-aligned in a column 104px wide, so the badges of a section line up without being stretched whatever the phase. A task cancelled SHALL show the "Cancelled" badge, never "Closed". Every phase badge of the app (Activity, task screen) SHALL use the same colours.

#### Scenario: Badge
- **WHEN** a task in merging is in Pull requests
- **THEN** its row shows a "Merging" badge

#### Scenario: Every phase its own colour
- **WHEN** the board shows a badge of every phase
- **THEN** each badge's text and ground are its phase's pair of the design library, and no two badges have the same ground

#### Scenario: Badges line up
- **WHEN** Not started shows a "Backlog" row and Pull requests shows a "Review" row and a "Merging" row
- **THEN** in each section the titles start at the same distance from the badges' left edge

#### Scenario: As wide as its text
- **WHEN** Done recently shows a "Closed" row and a "Cancelled" row
- **THEN** each badge starts at the left of its column, shows no dot, and the two badges differ in width

#### Scenario: Task screen
- **WHEN** a closed task is opened
- **THEN** its "Closed" badge beside the title shows no dot

### Requirement: Needs you cards
Needs you SHALL show one card per task, in the order the factory lists them, with the phase badge first, the title, one line saying why and since when ("<why> · waiting <elapsed since its last update>"), its main action as the card's one primary button, and at most one secondary action: a text link (see `desktop-board`, "Text links"), or for the pull request the pull request button at normal button height (see "Pull request links"), by its need, first match wins as in "What a task waits for".

#### Scenario: Questions
- **WHEN** a planning task is blocked with 5 open questions and was last updated 5 minutes ago
- **THEN** its card reads "5 questions from the planner · waiting 5 m" and offers the button "Answer 5 questions", which opens the task screen

#### Scenario: Findings
- **WHEN** a verification task is blocked with 2 findings awaiting decision
- **THEN** its card reads "2 findings to decide · waiting <t>" and offers the button "Decide 2 findings", which opens the task screen

#### Scenario: Plan gap
- **WHEN** a planning task is blocked by a plan gap from verification
- **THEN** its card reads "Sent back from Verification: the plan must change · waiting <t>" and offers the button "Decide", which opens the task screen

#### Scenario: Ready to build
- **WHEN** a task is ready to build
- **THEN** its card reads "The plan waits for your approval · waiting <t>" and offers the primary button "Build", which asks the factory to build it, and the link "Review plan", which opens the task screen

#### Scenario: Review waiting for approval
- **WHEN** a task in review waits for approval and its pull request is `https://github.com/o/r/pull/42`
- **THEN** its card reads "Pull request #42 waits for your approval · waiting <t>" and offers the primary button "Approve and merge", which asks the factory to approve it, and the pull request button "Open PR ↗", which opens the pull request outside the app

#### Scenario: Idle agent
- **WHEN** a building task is not blocked, no agent runs for it, it is not queued and the project is ready
- **THEN** its card reads "No agent is running · waiting <t>" and offers the button "Start agent", which asks the factory to run it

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
A Needs you card whose task is blocked without questions, findings or a plan gap SHALL be styled as a failure (red edge and red text) and read "Agent stuck: <why>[ (<failed checks>)] · gave up <ago>", where <why> and the failed checks depend on why the task is blocked. When the block came from the round cap (its blocked reason starts with "round cap reached") and the task has n failed gates, <why> is "<n> failed builds" for a building task and "<n> failed rounds" in another phase, followed by its failed checks when it has any. Any other block (an agent asking for help, a lost worktree, a round cap with no failed gate) SHALL show the blocked reason as <why> and no failed checks, whatever its failed gates. It SHALL offer "Retry" as its primary button, which resumes the task with nothing answered so the factory runs its agent again, and "See what failed" as a link, which opens the task screen.

#### Scenario: Stuck build
- **WHEN** a building task is blocked "round cap reached in building; gate failed: lint", has 3 failed gates, its failed checks are "lint" and it was last updated 20 minutes ago
- **THEN** its card, styled as a failure, reads "Agent stuck: 3 failed builds (lint) · gave up 20 m ago" and offers the primary button "Retry" and the link "See what failed"

#### Scenario: Stuck without a failed gate
- **WHEN** a building task is blocked "building stopped after 3 failed runs", has no failed gate and no failed checks, and was last updated 10 minutes ago
- **THEN** its card reads "Agent stuck: building stopped after 3 failed runs · gave up 10 m ago"

#### Scenario: Blocked for another reason after a failed gate
- **WHEN** a building task has 1 failed gate and failed checks "lint", its agent then reports that it needs a human with the reason "need an API token", and it was last updated 5 minutes ago
- **THEN** its card reads "Agent stuck: need an API token · gave up 5 m ago", with no failed build count and no failed checks

#### Scenario: Lost worktree after a failed gate
- **WHEN** a building task has 2 failed gates and its worktree goes missing, so it is blocked "the task's worktree is missing", and it was last updated 3 minutes ago
- **THEN** its card reads "Agent stuck: the task's worktree is missing · gave up 3 m ago", not "2 failed builds"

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
Running SHALL show one card per task, two per row, each with a top edge in its phase's colour, the phase badge, its progress (while building with a known plan progress, a progress bar filled to done / total and "<done>/<total> tasks"; otherwise "round <failed gates + 1>"), "agent running" with a green dot, the time since its agent started (left out when not known) and the task's cost beside it ("21 m · $9.40", see "Task cost"), the title, the live tail in the dark log box, and the link "Full log". A click anywhere on the card SHALL open the task's screen, except a click on "Full log" or on an image thumbnail, which does only its own action, and a click that ends a text selection, which does nothing.

#### Scenario: Building
- **WHEN** an agent has built a task for 21 minutes with plan progress 5 of 10 and the task's `cost_usd` is 9.4
- **THEN** its card shows a progress bar at 5 of 10 and reads "5/10 tasks", "agent running", "21 m · $9.40" and the title

#### Scenario: Build not started
- **WHEN** an agent builds a task with plan progress 0 of 4
- **THEN** its card shows an empty progress bar and reads "0/4 tasks"

#### Scenario: Cost not known
- **WHEN** an agent has planned a task for 5 minutes and the task's `cost_usd` is null
- **THEN** its card reads "5 m" and shows no "$"

#### Scenario: Planning
- **WHEN** an agent plans a task with no failed gates
- **THEN** its card reads "round 1" and shows no progress bar

#### Scenario: Building without plan progress
- **WHEN** an agent builds a task whose plan progress is not known and 2 gates failed
- **THEN** its card reads "round 3" and shows no progress bar

#### Scenario: Open from anywhere on the card
- **WHEN** the user clicks the card's progress, its live tail or its title
- **THEN** the task's screen opens

#### Scenario: Open while naming
- **WHEN** the task's title is still being named and the user clicks the card
- **THEN** the task's screen opens

#### Scenario: No Open task link
- **WHEN** the board shows a Running card
- **THEN** it has no "Open task" link

#### Scenario: Full log
- **WHEN** the user clicks "Full log" on a card whose `current_log` is L
- **THEN** the log dialog opens on L and the task's screen does not open

#### Scenario: Selecting text
- **WHEN** the user selects text in the card's live tail
- **THEN** the task's screen does not open

#### Scenario: Slots busy
- **WHEN** the scheduler runs 2 tasks across every project and starts at most 3 agents
- **THEN** the Running hint reads "2 of 3 agent slots busy"

### Requirement: Pull request rows
Pull requests SHALL show one row per task with the phase badge, the title, a line saying what the factory waits for, the CI checks summary ("✓ <passed>", "<n> running", "<n> failed", each left out at 0), the review state ("no review yet", "approved" or "changes requested"), the task's cost (see "Task cost"), the pull request button in its own column (see "Pull request links"), and the time since its last update.

#### Scenario: Waiting for CI
- **WHEN** a task in review waits for checks, 2 checks passed, 1 is pending, nobody reviewed and its `cost_usd` is 25.24
- **THEN** its row reads "watching for CI and review comments", "✓ 2", "1 running", "no review yet", "$25.24" and "PR ↗", and no "#<n>" of its pull request

#### Scenario: Merging
- **WHEN** a task is merging with 3 checks passed and an approved review
- **THEN** its row reads "merges when CI is green", "✓ 3" and "approved"

#### Scenario: Status not read yet
- **WHEN** a task in review has no `pull_request_status`
- **THEN** its row shows no checks summary and no review state

### Requirement: Queue rows
Queue SHALL show this project's tasks of the scheduler's queue in its order, each numbered by its place (from 1) in the whole queue across every project, with the phase badge, the title, a note ("paused", "not started: <problem>") when there is one, the task's cost (see "Task cost") and the time since `waiting_since`. Its header SHALL offer "Whole queue", which opens the Queue dialog.

#### Scenario: Numbering across projects
- **WHEN** the queue is `todo-cli/a`, `yarrtube/x`, `todo-cli/b`
- **THEN** the Queue section of `todo-cli` lists "1 … a" and "3 … b"

#### Scenario: Cost
- **WHEN** a queued task's `cost_usd` is 3.8
- **THEN** its row shows "$3.80" before its wait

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
Not started SHALL show one row per backlog task, latest update first, with the phase badge, the title, "Added <ago>" and a "Plan" button that asks the factory to plan it, disabled with the title "The project is not ready" while its project is not ready. It SHALL NOT show a cost.

#### Scenario: Plan
- **WHEN** the user clicks "Plan" on a backlog row
- **THEN** the app asks the factory to plan the task

#### Scenario: Not ready
- **WHEN** the project is not ready
- **THEN** every "Plan" button is disabled and sends nothing

#### Scenario: No cost
- **WHEN** a backlog task's `cost_usd` is 1.5
- **THEN** its row shows no "$"

### Requirement: Done recently rows
Done recently SHALL show one row per task closed or cancelled in the board's 7 days, latest first: the phase badge, the title, then on the right the cost (see "Task cost", tooltip "Cost"), how and when it ended (see "Ended text") and the pull request button when it has one. The columns SHALL line up, each as wide as its widest cell. A row SHALL NOT show the agent time nor a "Merged" badge. The Archive SHALL use the same row (see `desktop-archive`).

#### Scenario: Merged and cancelled today
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and cost 18.8, and one was cancelled at 09:12 today with no pull request and cost 1.5
- **THEN** Done recently lists the first with a "Closed" badge, "$18.80", "✓ Merged at 11:30" and the "PR ↗" button, then the second with a "Cancelled" badge, "$1.50" and "✕ Cancelled at 09:12", and no pull request button

#### Scenario: No agent time
- **WHEN** a task done recently cost $4.00 over 25 minutes of agent time
- **THEN** its row shows "$4.00" and no "25 m"

#### Scenario: Images beside the title
- **WHEN** a task on the board has images attached (`attachment_names` in the board's listing)
- **THEN** a 28px thumbnail of each follows its title, in the order attached, and clicking one opens it at full size in a dialog named after the image

### Requirement: Ended text
How a done row's task ended SHALL read "✓ Merged" in green for a closed task whose `pull_request_status.state` is `merged`, "✕ Cancelled" in grey for a cancelled task, "✕ PR closed" in grey for an archived task whose pull request closed without a merge, "Closed" in grey otherwise; then the local day: nothing for today, "yesterday", or "on <Mon> <ordinal>" ("on Dec 6th"), with ", <year>" in another year; then "at <hh:mm>".

#### Scenario: Ended on earlier days
- **WHEN** on Tuesday 8 Dec a task merged yesterday at 15:30 and another was cancelled on Sunday 6 Dec at 09:05
- **THEN** their rows read "✓ Merged yesterday at 15:30" and "✕ Cancelled on Dec 6th at 09:05"

#### Scenario: Another year
- **WHEN** a task in the Archive was cancelled on 4 Nov 2025 at 10:00
- **THEN** its row reads "✕ Cancelled on Nov 4th, 2025 at 10:00"

#### Scenario: Closed without a merge
- **WHEN** a task closed today has pull request #53 whose `pull_request_status.state` is `closed`, or has no `pull_request_status`
- **THEN** its row shows "Closed at <hh:mm>" and the "PR ↗" button, never "✓ Merged" nor "✓ closed"

### Requirement: Pull request links
Every pull request reference on the board and in the Archive SHALL be a small outlined button-look link (role `link`, `href` the pull request's URL) showing the GitHub mark (14px, not part of its name), "PR" and "↗", 26px tall, with the tooltip "Open the pull request on GitHub", and never the pull request's number; on the Needs you approval card it reads "Open PR ↗" at normal button height. The task screen SHALL keep the text link "PR #<n> ↗" with the GitHub mark (see `desktop-board`, "Text links"). Either SHALL open the pull request outside the app, the way the app opens other outside links; a failure to open it SHALL be said as a notice.

#### Scenario: Open from Done today
- **WHEN** the user clicks "PR ↗" in Done recently
- **THEN** the app asks to open the task's `pull_request_url` outside the app

#### Scenario: GitHub mark
- **WHEN** Pull requests shows a task with pull request #48
- **THEN** its link is named "PR ↗", starts with the GitHub mark, has the tooltip "Open the pull request on GitHub", and no "#48" appears in it

#### Scenario: Archive uses the board's button
- **WHEN** the Archive lists a task with pull request #48
- **THEN** its link is the "PR ↗" button with the tooltip "Open the pull request on GitHub", and no "#48" appears in it

### Requirement: Done recently leaves archived tasks out
Done recently's header SHALL read "Done recently", with no hint. The board SHALL never show an archived task: the factory leaves them out of the board (see `task-lifecycle`).

#### Scenario: Header
- **WHEN** a task was closed today
- **THEN** Done recently's header reads "Done recently" with no hint

#### Scenario: Cancelled last week
- **WHEN** a task was cancelled last week
- **THEN** no section of the board shows it

### Requirement: Task cost
The board SHALL show a task's cost, from its `cost_usd`, as "$<dollars>" with two decimals ("$9.40"), in muted, right-aligned tabular figures, in a fixed column placed before the row's time. While `cost_usd` is null, 0 or absent (a factory server older than the field), the cost SHALL be left out, leaving its column empty.

#### Scenario: Known
- **WHEN** a task in review has `cost_usd` 23.1
- **THEN** its row shows "$23.10"

#### Scenario: Not known yet
- **WHEN** a queued task has `cost_usd` null, and another has `cost_usd` 0
- **THEN** neither row shows a "$"

#### Scenario: Older server
- **WHEN** the factory's task JSON has no `cost_usd`
- **THEN** the board shows no cost and never "NaN"
