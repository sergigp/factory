## MODIFIED Requirements

### Requirement: Board sections
The board SHALL show, in this order, the sections "Needs you", "Running", "Pull requests", "Queue", "Not started" and "Done recently", each a region named by its title, with a header holding the title and a muted hint ("Done recently" has none). A section with no task SHALL NOT be shown. Each task of the project SHALL be in at most one section.

#### Scenario: Order
- **WHEN** the project has a task for every section
- **THEN** the board shows Needs you, Running, Pull requests, Queue, Not started and Done recently, in that order, with the hints "nothing moves until you act", "<n> of <max> agent slots busy", "the factory watches CI and reviews · no agent slot used", "waiting for a free agent slot · drag to change the order", "backlog" and no hint for Done recently

#### Scenario: Empty section
- **WHEN** no task of the project is in review or merging
- **THEN** no "Pull requests" region is shown

### Requirement: Which section a task goes in
A task SHALL go in the first section that takes it: closed or cancelled with its last update at or after the local midnight 2 days before today (today, yesterday or the day before) → Done recently, earlier → none; agent running → Running; backlog → Not started; `waits_on` "human" → Needs you; `waits_on` "pull-request" → Pull requests; in the scheduler's queue → Queue; any other (no agent, not queued, or the project not ready) → Needs you.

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
Every card and row SHALL show the task's phase as a badge with its name ("Planning", "Ready to build", "Building", …), in the phase's own text and ground colours, including Review, Revise and Merging; no two phases SHALL share a ground. On the board (sections and Activity) and in the Archive's rows a badge SHALL have no dot and be as wide as its text: 20px tall, 0 8px padding, 11px text in weight 600, radius 4. In a row, the badge SHALL come first, after the queue's handle and place, left-aligned in a column 104px wide, so the badges of a section line up without being stretched whatever the phase. A task cancelled SHALL show the "Cancelled" badge, never "Closed". Every phase badge of the app (Activity, task screen) SHALL use the same colours.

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

## ADDED Requirements

### Requirement: Done recently rows
Done recently SHALL show one row per task closed or cancelled in the board's 3 days, latest first: the phase badge, the title, then on the right the cost (see "Task cost", tooltip "Cost"), how and when it ended (see "Ended text") and the pull request button when it has one. The columns SHALL line up, each as wide as its widest cell. A row SHALL NOT show the agent time nor a "Merged" badge. The Archive SHALL use the same row (see `desktop-archive`).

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

### Requirement: Done recently leaves archived tasks out
Done recently's header SHALL read "Done recently", with no hint. The board SHALL never show an archived task: the factory leaves them out of the board (see `task-lifecycle`).

#### Scenario: Header
- **WHEN** a task was closed today
- **THEN** Done recently's header reads "Done recently" with no hint

#### Scenario: Cancelled last week
- **WHEN** a task was cancelled last week
- **THEN** no section of the board shows it

## REMOVED Requirements

### Requirement: Done today rows
**Reason**: The section shows the last 3 days and is named "Done recently"; its rows are now the done row shared with the Archive.
**Migration**: See "Done recently rows".

### Requirement: Done today leaves archived tasks out
**Reason**: Renamed with the section.
**Migration**: See "Done recently leaves archived tasks out".
