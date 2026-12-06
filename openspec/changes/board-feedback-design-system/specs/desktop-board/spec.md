## ADDED Requirements

### Requirement: Text links
Every text link of the board, the task screen and the Archive (pull request links, "Open task", "Full log", "See what failed", "Open PR #<n> ↗", "Review plan", "Earlier activity ▸", "Whole queue", "Archive", "Settings", …) SHALL look the same: the link colour, 12px, regular weight, no underline until hovered, the same spacing. A link that cancels or removes something SHALL be in the failure red instead.

#### Scenario: Danger link
- **WHEN** the task screen shows "Cancel task"
- **THEN** it is in the failure red, 12px, regular weight and not underlined until hovered

#### Scenario: Pull request link
- **WHEN** the board shows "PR #53 ↗" in Pull requests and in Done today
- **THEN** both are in the link colour, 12px, regular weight and not underlined, and are underlined while hovered

#### Scenario: Links alike
- **WHEN** the board shows "Open task" and "Full log" on a Running card, "Earlier activity ▸" under Activity and "Whole queue" in the Queue header
- **THEN** each has the same colour, size, weight and underline as "PR #53 ↗"

### Requirement: Design tokens only
Outside the design library, every colour, type size, font weight, radius, shadow and spacing the app draws SHALL come from the design library's tokens. Spacing of 1 or 2 px (hairline offsets) MAY stay as it is.

#### Scenario: A new rule
- **WHEN** a style outside the design library sets a colour, a font size, a weight, a radius, a shadow or a padding, margin or gap above 2 px by value
- **THEN** the desktop app's tests fail and name the rule

## MODIFIED Requirements

### Requirement: Top bar
The board's top bar SHALL show, on the left, "<n> need you · <n> agents running · <n> pull requests open · <n> queued · <n> done today", its first part in bold; on the right the project menu, an "Archive" link, a "Settings" link and a "+ New task" button. The counts SHALL be, for the project on screen, the tasks in Needs you, the tasks with an agent running, the tasks in review, revise or merging, the tasks in Queue and the tasks in Done today (see `desktop-board-sections`). It SHALL NOT show the brand "Factory", a Queue button, the agents at work, a count or a link for cancelled tasks, nor the Claude usage (the sidebar shows it, see `desktop-claude-usage`). The project menu's list SHALL open aligned to the right edge of its button; on screens 600px wide or narrower it SHALL instead open below the top bar, aligned to the top bar's right edge, so it never overflows the viewport.

#### Scenario: Project menu on a narrow screen
- **WHEN** the user opens the project menu on a screen 600px wide or narrower
- **THEN** the menu list opens below the top bar, aligned to its right edge, and lies wholly inside the viewport

#### Scenario: Counts
- **WHEN** the project has 3 tasks needing the human, 2 agents running, 2 tasks in review or merging, 3 queued tasks and 2 tasks done today
- **THEN** the top bar reads "3 need you · 2 agents running · 2 pull requests open · 3 queued · 2 done today", "3 need you" in bold

#### Scenario: Nothing in progress
- **WHEN** a project has tasks but no agent is at work in any project
- **THEN** the top bar shows "0 agents running" and no "No agent at work"

#### Scenario: Layout
- **WHEN** the board of a project is shown, an agent is at work and the Claude usage is known
- **THEN** the top bar has no "Factory" brand, no Queue button, no "Agents at work" list and no "Claude usage", starts with the counts, and ends with the project menu, "Archive", "Settings" and "+ New task", in that order

#### Scenario: Queue button
- **WHEN** three tasks of two projects wait in the scheduler's queue, one of them of the project on screen
- **THEN** the top bar shows no Queue button and reads "1 queued"

#### Scenario: Top bar actions
- **WHEN** the user clicks "Archive", "Settings" or "+ New task"
- **THEN** the Archive screen (see `desktop-archive`), the settings dialog or the new task dialog opens

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers. The line SHALL be in the human's tone for a need that waits on the human, in the agent's tone (blue) only for an agent at work, and in the neutral tone otherwise, a queued task included.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, plan-gap, blocked, plan, agent, not-ready, agent-idle, queued, paused, approve, merging or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: decide how the plan changes", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request|revising the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Waiting on you: approve the pull request", "Merging the pull request", "Not started"

#### Scenario: Review status lines
- **WHEN** a task's need is review and it waits for `checks`, for `mergeability`, or for nothing named
- **THEN** its status reads "In review: waiting for CI", "In review: waiting for GitHub to check for conflicts" or "In review: the factory watches the pull request", in the neutral tone

#### Scenario: Queued in the neutral tone
- **WHEN** a building task is second of two in the scheduler's queue and no agent runs for it
- **THEN** its status "Waiting for an agent: 2 of 2 in the queue" is in the neutral tone, not the agent's blue

#### Scenario: Waiting for the usage limit
- **WHEN** a task's need is limited, the scheduler's `usage_limit_resets_at` is today at 19:30 local time, and its phase time is not known
- **THEN** its status reads "Waiting: the Claude usage limit resets at 19:30" (the reset time as the app's clock times say it: "3 Dec 19:30" on another day), in neutral tone

#### Scenario: Idle with a problem
- **WHEN** a task's need is agent-idle and it has a `problem` P
- **THEN** its status reads "Waiting on you: P"

#### Scenario: Agent at work for a while
- **WHEN** an agent builds a task whose `phase_clock` is `{ "seconds": 600, "since": <55 minutes ago> }`
- **THEN** its status reads "Agent is building · 1 h 5 m"

#### Scenario: Phase time stopped while waiting on you
- **WHEN** a verification task waits on 2 findings and its `phase_clock` is `{ "seconds": 2400, "since": null }`
- **THEN** its status reads "Waiting on you: 2 findings to decide · 40 m", whatever the time

### Requirement: Relative times
The app SHALL say a past time as "just now" under a minute, "<n> m ago" under an hour, "<n> h ago" under a day, and otherwise "<day> <short month>" (en-GB), refreshing every 30 seconds.

#### Scenario: Minutes
- **WHEN** a building task gave up 20 minutes ago
- **THEN** its Needs you card says "gave up 20 m ago"

#### Scenario: Hours
- **WHEN** a backlog task was added 3 hours and 10 minutes ago
- **THEN** its card says "Added 3 h ago"

#### Scenario: Days
- **WHEN** a backlog task was added two days ago on 28 November
- **THEN** its card says "Added 28 Nov"

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 m" under a minute, "<n> m" under an hour and "<h> h <m> m" otherwise, minutes not padded, refreshed every 30 seconds. A time that is not known SHALL be left out of the text that would say it. A phase time is not known when `phase_clock` is null, missing from the task's JSON (a factory server older than the field) or its `since` is not a valid time; an agent's start is not known when `agent_started_at` is null, missing or not a valid time. The app SHALL never show "NaN".

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 5 m"

#### Scenario: Under a minute
- **WHEN** an agent started 20 seconds ago
- **THEN** its elapsed time reads "<1 m"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `phase_clock` is null
- **THEN** its status on the task screen reads "Agent is building"

#### Scenario: Server older than the phase clock
- **WHEN** an agent runs a building task and the factory's task JSON has neither `phase_clock` nor `agent_started_at`
- **THEN** its Running card shows no time and the Logs tab starts with "An agent is at work."

#### Scenario: Not a valid time
- **WHEN** an agent runs a building task whose `phase_clock.since` and `agent_started_at` are "not a time"
- **THEN** its Running card shows no time and the Logs tab's scheduler line reads "An agent is at work."

## REMOVED Requirements

### Requirement: Agents at work in the top bar
**Reason**: The design's top bar has no list of agents; the Running section shows every busy agent slot of the project with its time, and the Claude usage widget says when agents are paused.
**Migration**: None: the agents at work are read in Running; agents of other projects show on those projects' boards.
