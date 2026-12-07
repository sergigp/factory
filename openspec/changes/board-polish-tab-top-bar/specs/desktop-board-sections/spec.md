## MODIFIED Requirements

### Requirement: Task titles on the board
Every card and row SHALL show the task's "#<number>" in muted text (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";", as a button in regular weight that opens the task screen, clamped to 2 lines, with the full description as its tooltip. A task without a title whose `title_pending` is true SHALL instead show a spinner and "Naming the task…", with no action.

#### Scenario: Title being made
- **WHEN** a backlog task has no title and `title_pending` true
- **THEN** its row in Not started shows "Naming the task…" and no "Plan" button

#### Scenario: Trailing punctuation
- **WHEN** a task with no title, number 7, is described "Add a --due flag to the add command, and:"
- **THEN** its title button reads "#7 Add a --due flag to the add command, and"

#### Scenario: Number in every section
- **WHEN** task number 53 titled "Board redesign" is in Needs you, Running, Pull requests, Queue, Not started or Done today
- **THEN** its title button reads "#53 Board redesign", "#53" in muted text, and opens its task screen

#### Scenario: Task without a number
- **WHEN** a task's `number` is null
- **THEN** its title button reads its title alone

### Requirement: Phase badge
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own text and ground colours, including Review, Revise and Merging; no two phases SHALL share a ground. On the board (sections and Activity) a badge SHALL have no dot and be as wide as its text: 20px tall, 0 8px padding, 11px text in weight 600, radius 4. In a row, the badge SHALL come first, after the queue's handle and place, left-aligned in a column 104px wide, so the badges of a section line up without being stretched whatever the phase. A task cancelled SHALL show the "Cancelled" badge, never "Closed". Every phase badge of the app (Activity, task screen) SHALL use the same colours.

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
- **WHEN** Done today shows a "Closed" row and a "Cancelled" row
- **THEN** each badge starts at the left of its column, is narrower than the column, shows no dot, and the two badges differ in width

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

### Requirement: Running cards
Running SHALL show one card per task, two per row, each with a top edge in its phase's colour, the phase badge, its progress ("plan task <i> of <n>" while building with a known plan progress, i being done + 1 capped at n; otherwise "round <failed gates + 1>"), "agent running" with a green dot, the time since its agent started (left out when not known) and the task's cost beside it ("21 m · $9.40", see "Task cost"), the title, the live tail in the dark log box, and the links "Open task" and "Full log".

#### Scenario: Building
- **WHEN** an agent has built a task for 21 minutes with plan progress 5 of 10 and the task's `cost_usd` is 9.4
- **THEN** its card reads "plan task 6 of 10", "agent running", "21 m · $9.40" and the title

#### Scenario: Cost not known
- **WHEN** an agent has planned a task for 5 minutes and the task's `cost_usd` is null
- **THEN** its card reads "5 m" and shows no "$"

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

### Requirement: Done today rows
Done today SHALL show one row per task closed or cancelled today, latest first, with the phase badge, the title, its outcome ("✓ Merged" in green for a closed task whose `pull_request_status.state` is `merged`, "✕ Cancelled" in grey for a cancelled task, nothing otherwise), the task's cost (see "Task cost"), the pull request button in its own column when it has a pull request (see "Pull request links"), and the time of day it ended. It SHALL NOT show a "Merged" label in a badge.

#### Scenario: Merged and cancelled
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and cost 18.8, and one was cancelled at 09:12 today with no pull request and cost 1.5
- **THEN** Done today lists the first with a "Closed" badge, "✓ Merged", "$18.80", the "PR ↗" button and "11:30", then the second with a "Cancelled" badge, "✕ Cancelled", "$1.50" and "09:12", and no pull request button

#### Scenario: Closed without a merge
- **WHEN** a task closed today has pull request #53 whose `pull_request_status.state` is `closed`, or has no `pull_request_status`
- **THEN** its row shows the "PR ↗" button and no outcome, never "✓ Merged" nor "✓ closed"

### Requirement: Pull request links
Every pull request reference on the board SHALL be a small outlined button-look link (role `link`, `href` the pull request's URL) showing the GitHub mark (14px, not part of its name), "PR" and "↗", 26px tall, with the tooltip "Open the pull request on GitHub", and never the pull request's number; on the Needs you approval card it reads "Open PR ↗" at normal button height. The task screen and the Archive SHALL keep the text link "PR #<n> ↗" with the GitHub mark (see `desktop-board`, "Text links"). Either SHALL open the pull request outside the app, the way the app opens other outside links; a failure to open it SHALL be said as a notice.

#### Scenario: Open from Done today
- **WHEN** the user clicks "PR ↗" in Done today
- **THEN** the app asks to open the task's `pull_request_url` outside the app

#### Scenario: GitHub mark
- **WHEN** Pull requests shows a task with pull request #48
- **THEN** its link is named "PR ↗", starts with the GitHub mark, has the tooltip "Open the pull request on GitHub", and no "#48" appears in it

#### Scenario: Archive keeps the number
- **WHEN** the Archive lists a task with pull request #48
- **THEN** its link reads "PR #48 ↗"

## ADDED Requirements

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
