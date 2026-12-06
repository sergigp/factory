## MODIFIED Requirements

### Requirement: Phase badge
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own text and ground colours, including Review, Revise and Merging; no two phases SHALL share a ground. In a row, the badge SHALL come first, after the queue's handle and place, in a column of one fixed width, so the badges of a section line up whatever the phase. Every phase badge of the app (Activity, task screen) SHALL use the same colours.

#### Scenario: Badge
- **WHEN** a task in merging is in Pull requests
- **THEN** its row shows a "Merging" badge

#### Scenario: Every phase its own colour
- **WHEN** the board shows a badge of every phase
- **THEN** each badge's text and ground are its phase's pair of the design library, and no two badges have the same ground

#### Scenario: Badges line up
- **WHEN** Not started shows a "Backlog" row and Pull requests shows a "Review" row and a "Merging" row
- **THEN** in each section the titles start at the same distance from the badges' left edge

### Requirement: Needs you cards
Needs you SHALL show one card per task, in the order the factory lists them, with the phase badge first, the title, one line saying why and since when ("<why> · waiting <elapsed since its last update>"), its main action as the card's one primary button, and at most one secondary action as a text link (see `desktop-board`, "Text links"), by its need, first match wins as in "What a task waits for".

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
- **THEN** its card reads "Pull request #42 waits for your approval · waiting <t>" and offers the primary button "Approve and merge", which asks the factory to approve it, and the link "Open PR #42 ↗", which opens the pull request outside the app

#### Scenario: Idle agent
- **WHEN** a building task is not blocked, no agent runs for it, it is not queued and the project is ready
- **THEN** its card reads "No agent is running · waiting <t>" and offers the button "Start agent", which asks the factory to run it

#### Scenario: Project not ready
- **WHEN** a planning task's project is not ready and no agent runs for it
- **THEN** its card reads "No agent starts until the project is ready · waiting <t>" and offers no action

#### Scenario: Move refused
- **WHEN** the factory refuses "Build", "Approve and merge", "Start agent" or "Retry"
- **THEN** the refusal banner shows the factory's message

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

### Requirement: Running cards
Running SHALL show one card per task, two per row, each with a top edge in its phase's colour, the phase badge, its progress ("plan task <i> of <n>" while building with a known plan progress, i being done + 1 capped at n; otherwise "round <failed gates + 1>"), "agent running" with a green dot, the time since its agent started (left out when not known), the title, the live tail in the dark log box, and the links "Open task" and "Full log".

#### Scenario: Building
- **WHEN** an agent has built a task for 21 minutes with plan progress 5 of 10
- **THEN** its card reads "plan task 6 of 10", "agent running", "21 m" and the title

#### Scenario: Planning
- **WHEN** an agent plans a task with no failed gates
- **THEN** its card reads "round 1"

#### Scenario: Full log
- **WHEN** the user clicks "Full log" on a card whose `current_log` is L
- **THEN** the log dialog opens on L

#### Scenario: Slots busy
- **WHEN** the scheduler runs 2 tasks across every project and starts at most 3 agents
- **THEN** the Running hint reads "2 of 3 agent slots busy"

### Requirement: Done today rows
Done today SHALL show one row per task closed or cancelled today, latest first, with the phase badge, the title, a "Merged" label for a closed task whose `pull_request_status.state` is `merged`, its pull request link with the GitHub mark when it has one (see "Pull request links"), and the time of day it ended. It SHALL NOT repeat what the badge says ("closed", "cancelled").

#### Scenario: Merged and cancelled
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and one was cancelled at 09:12 today
- **THEN** Done today lists the first with a "Closed" badge, a "Merged" label, the link "PR #41 ↗" with the GitHub mark and "11:30", then the second with a "Cancelled" badge and "09:12" only

#### Scenario: Closed without a merge
- **WHEN** a task closed today has pull request #53 whose `pull_request_status.state` is `closed`, or has no `pull_request_status`
- **THEN** its row shows the link "PR #53 ↗" and no "Merged" label, never "✓ closed"

### Requirement: Pull request links
Every pull request reference on the board, the task screen and the Archive ("PR #<n> ↗") SHALL be a link (role `link`, name "PR #<n> ↗", `href` the pull request's URL) with the GitHub mark before its text, that opens the pull request outside the app, the way the app opens other outside links; a failure to open it SHALL be said as a notice. It SHALL look like every other text link (see `desktop-board`, "Text links").

#### Scenario: Open from Done today
- **WHEN** the user clicks "PR #53 ↗" in Done today
- **THEN** the app asks to open the task's `pull_request_url` outside the app

#### Scenario: GitHub mark
- **WHEN** Pull requests shows a task with pull request #48
- **THEN** its link "PR #48 ↗" starts with the GitHub mark, which is not part of the link's name
