## MODIFIED Requirements

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers. The line SHALL be in the human's tone for a need that waits on the human, in the agent's tone (blue) only for an agent at work, and in the neutral tone otherwise, a queued task included.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, blocked, plan, agent, not-ready, agent-idle, queued, paused, merge or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Pull request is open. Review and merge it on GitHub.", "Not started"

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
- **THEN** its status reads "Agent is building · 1 h 05 min"

#### Scenario: Phase time stopped while waiting on you
- **WHEN** a verification task waits on 2 findings and its `phase_clock` is `{ "seconds": 2400, "since": null }`
- **THEN** its status reads "Waiting on you: 2 findings to decide · 40 min", whatever the time

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen, clamped to 2 lines, without a trailing ",", ":" or ";", and with the full description as its tooltip. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A cancelled card SHALL be shown quieter still, with a muted "Cancelled" tag next to its title and "Cancelled <day> <Mon>", the day of its last update. A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line as their only time, with no time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min", no "<n> min ago" line, and offers no button

#### Scenario: Cancelled card
- **WHEN** a task was cancelled on 28 November
- **THEN** its card in Closed is quieter than a closed card, shows a "Cancelled" tag next to its title, reads "Cancelled 28 Nov" and offers no button

#### Scenario: Title with trailing punctuation
- **WHEN** a task with no title is described "Add a --due flag to the add command, and:"
- **THEN** its card's button reads "Add a --due flag to the add command, and" with the whole description as tooltip

#### Scenario: Long title
- **WHEN** a task's title or description runs over more than 2 lines of its card, in a column, in Closed or in the "Waiting on you" strip
- **THEN** the card shows its first 2 lines only

#### Scenario: Start planning from the board
- **WHEN** the user clicks "Start planning" on a backlog card
- **THEN** the app asks the factory to plan the task and the card moves to Planning when the board updates
- **AND** a refusal is shown in the refusal banner

#### Scenario: Start planning in a project that is not ready
- **WHEN** the project on screen is not ready
- **THEN** every backlog card's "Start planning" button is disabled, its title reads "The project is not ready", and clicking it sends nothing

#### Scenario: Titled task
- **WHEN** a task described in ten lines has the title "Due dates and overdue filter for todos"
- **THEN** its card's button reads "Due dates and overdue filter for todos"

#### Scenario: Title arrives
- **WHEN** a task was just added and has no title yet
- **THEN** its card's button reads its description, and reads its title once the factory gave it one and the board updates

### Requirement: Relative times
The app SHALL say a past time as "just now" under a minute, "<n> min ago" under an hour, "<n> h ago" under a day, and otherwise "<day> <short month>" (en-GB), refreshing every 30 seconds.

#### Scenario: Hours
- **WHEN** a backlog task was added 3 hours and 10 minutes ago
- **THEN** its card says "Added 3 h ago"

#### Scenario: Days
- **WHEN** a backlog task was added two days ago on 28 November
- **THEN** its card says "Added 28 Nov"

### Requirement: Waiting on you strip
Above the columns the board SHALL show a "Waiting on you · <n>" strip with a card per waiting task of the project, in the order the factory lists them, each at most 420px wide, with its title, or its description while it has none (opening the task), a sentence saying why and its next move. For each other project with waiting tasks it SHALL show a pill "<n> waiting in <project>" that switches to that project. When no task of the project waits, the strip SHALL show only those pills, with no heading; when no project has a waiting task, the board SHALL show no strip at all.

#### Scenario: One waiting task
- **WHEN** one task of the project waits on the human and the window is 1400px wide
- **THEN** its strip card is 420px wide, not the width of the window

#### Scenario: Other projects waiting
- **WHEN** `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows "1 waiting in yarrtube", which switches to `yarrtube`

#### Scenario: Nothing waiting here, something elsewhere
- **WHEN** no task of `todo-cli` waits on the human, `yarrtube` has 1 waiting task and the user is on `todo-cli`
- **THEN** the strip shows only the pill "1 waiting in yarrtube", with no "Waiting on you · 0" heading and no "Nothing here needs you."

#### Scenario: Nothing waiting
- **WHEN** no task of any project waits on the human
- **THEN** the board shows no "Waiting on you" strip above the columns

#### Scenario: Titled waiting task
- **WHEN** a waiting task has a title
- **THEN** its strip card's button reads the title
