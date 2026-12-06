## MODIFIED Requirements

### Requirement: Phase columns
The board SHALL show one column per phase in the order Backlog, Planning, Ready to build, Building, Verification, Publishing, Review, Revise, Merging, Closed, each headed "<Phase> · <count>". Cancelled tasks SHALL appear in the Closed column, together with the closed ones, and count in its heading. Within a column, cards SHALL be ordered by last update, latest first. A column with no tasks SHALL be folded into a narrow rail labelled "<Phase>, no tasks".

#### Scenario: Ordering
- **WHEN** two tasks are in Building
- **THEN** the one updated last is on top

#### Scenario: Empty column folds
- **WHEN** no task is in Publishing
- **THEN** the Publishing column is shown folded, headed "Publishing · 0"

#### Scenario: Cancelled tasks in Closed
- **WHEN** a project has 3 closed tasks and 2 cancelled tasks
- **THEN** the Closed column is headed "Closed · 5" and holds the five cards, latest update first

#### Scenario: Review loop columns
- **WHEN** one task is in review, one in revise and one in merging
- **THEN** they are in the Review, Revise and Merging columns, between Publishing and Closed

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; blocked with a `plan_gap` → plan-gap; other blocked → blocked; backlog → start; ready-to-build → plan; review waiting for `approval` → approve; review → review; merging → merging; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, limited if the scheduler's `usage_limit_resets_at` is set, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, plan-gap, blocked, plan, approve, not-ready or agent-idle. A task without `plan_gap` (as from a server older than the field) SHALL be read as having none, and one without `waiting_for` as waiting for nothing.

#### Scenario: Blocked with questions
- **WHEN** a task is blocked and has 2 open questions and findings to decide
- **THEN** its need is questions

#### Scenario: Blocked by a plan gap
- **WHEN** a planning task is blocked, has no open questions and its `plan_gap` is `{ "from": "building", "reason": R }`
- **THEN** its need is plan-gap and it waits on the human

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it, its project is ready and the scheduler does not list it
- **THEN** it waits on the human (agent-idle)

#### Scenario: Agent's move in a project that is not ready
- **WHEN** a planning task is not blocked, no agent runs for it and its project is not ready
- **THEN** its need is not-ready and it waits on the human

#### Scenario: Backlog is not waiting
- **WHEN** a task is in the backlog
- **THEN** it is not counted as waiting on the human

#### Scenario: Queued for an agent
- **WHEN** a building task is not blocked, no agent runs for it, and it is second of three in the scheduler's queue with no problem, not paused
- **THEN** its need is queued and it does not wait on the human

#### Scenario: Paused
- **WHEN** a building task's queue entry is paused
- **THEN** its need is paused and it does not wait on the human

#### Scenario: Waiting for the usage limit
- **WHEN** a building task is in the scheduler's queue with no problem, not paused, and the scheduler's `usage_limit_resets_at` is set
- **THEN** its need is limited and it does not wait on the human

#### Scenario: In review
- **WHEN** a task in review waits for `checks`
- **THEN** its need is review and it does not wait on the human

#### Scenario: Waiting for an approval
- **WHEN** a task in review waits for `approval`
- **THEN** its need is approve and it waits on the human

#### Scenario: Revise agent at work
- **WHEN** an agent runs a task in revise
- **THEN** its need is agent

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
- **THEN** its status reads "Agent is building · 1 h 05 min"

#### Scenario: Phase time stopped while waiting on you
- **WHEN** a verification task waits on 2 findings and its `phase_clock` is `{ "seconds": 2400, "since": null }`
- **THEN** its status reads "Waiting on you: 2 findings to decide · 40 min", whatever the time

### Requirement: Task cards
Each card SHALL show the task's title, or its description while it has none, as a button that opens the task screen, clamped to 2 lines, without a trailing ",", ":" or ";", and with the full description as its tooltip. A card whose task has no title and whose `title_pending` is true SHALL instead be a skeleton: a spinner and "Naming the task…", with no description, no status line and no action; a task without `title_pending` (as from a server older than the field) SHALL be read as not pending. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A cancelled card SHALL be shown quieter still, with a muted "Cancelled" tag next to its title and "Cancelled <day> <Mon>", the day of its last update. A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line as their only time, with no time since the last update. Waiting cards SHALL be highlighted. A card of a task in review, revise or merging SHALL show its route, "Merges alone" or "Needs a person". Only cards of tasks in review, revise or merging ("Open pull request") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min", no "<n> min ago" line, and offers no button

#### Scenario: Review card
- **WHEN** a task in review has route `human` and waits for CI
- **THEN** its card reads "In review: waiting for CI" and "Needs a person", and offers "Open pull request" only

#### Scenario: Cancelled card
- **WHEN** a task was cancelled on 28 November
- **THEN** its card in Closed is quieter than a closed card, shows a "Cancelled" tag next to its title, reads "Cancelled 28 Nov" and offers no button

#### Scenario: Title with trailing punctuation
- **WHEN** a task with no title and no title pending is described "Add a --due flag to the add command, and:"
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

#### Scenario: Title being made
- **WHEN** a task was just added, has no title and its `title_pending` is true
- **THEN** its card shows a spinner and "Naming the task…", not its description, and offers no "Start planning"

#### Scenario: Title arrives
- **WHEN** a card shows "Naming the task…" and the factory gives the task its title and the board updates
- **THEN** the card's button reads the title

#### Scenario: Title fails
- **WHEN** a card shows "Naming the task…" and the title agent fails, so the task has no title and `title_pending` false when the board updates
- **THEN** the card's button reads the task's description, as for a task without a title

### Requirement: Waiting card sentences and moves
Each waiting card SHALL say why it waits and offer the move for its need. "Start agent" SHALL ask the factory to run the task's agent now, a refusal going to the banner; "Open worktree" SHALL open the worktree in VS Code (see `desktop-shell`), a failure shown as a passing notice; every other move SHALL open the task screen.

#### Scenario: Questions
- **WHEN** a task waits on 2 questions
- **THEN** its card says "The planner has 2 questions for you." and offers "Answer 2 questions"

#### Scenario: Findings
- **WHEN** a task waits on 1 finding
- **THEN** its card says "Verification found 1 thing that needs your decision." and offers "Decide"

#### Scenario: Plan gap
- **WHEN** a task's need is plan-gap and its `plan_gap` says it was sent back from verification
- **THEN** its card says "Sent back from Verification: the plan must change." and offers "Decide", and no "Open worktree"

#### Scenario: Plan
- **WHEN** a task's plan waits for approval
- **THEN** its card says "The plan is written and needs your approval before anything is built." and offers "Review plan"

#### Scenario: Pull request to approve
- **WHEN** a task's need is approve
- **THEN** its card says "The pull request is green and needs a person's approval before it merges." and offers "Review pull request"

#### Scenario: Idle agent
- **WHEN** a building task has no agent running and no problem
- **THEN** its card says "It is ready for building, and no agent is running." and offers "Start agent"

#### Scenario: Idle agent with a problem
- **WHEN** a building task has no agent running and its `problem` is P
- **THEN** its card says "It is ready for building, and its last run did not go through: P." and offers "Start agent"

#### Scenario: Project not ready
- **WHEN** a planning task's need is not-ready
- **THEN** its card says "It is ready for planning, and no agent starts until the project is ready." and offers no "Start agent"

#### Scenario: Blocked
- **WHEN** a task is blocked in Building with reason R and failed checks C
- **THEN** its card says "Stopped in Building: R." and "Failed check: C." and offers "See what failed" and, if it has a worktree, "Open worktree"

### Requirement: Empty project
A project with no task at all SHALL show "No tasks in <project> yet", a short explanation, an "Add the first task" button opening the new task dialog, and who moves a task in each phase, instead of the strip and columns. A project whose only tasks are cancelled SHALL show its columns.

#### Scenario: Who moves
- **WHEN** an empty project is shown
- **THEN** it lists Backlog "You", Planning "Agent, asks you", Ready to build "You approve", Building, Verification, Publishing and Revise "Agent", Review "The factory watches; you approve when it needs a person", Merging "The factory", Closed "Done"

#### Scenario: First task
- **WHEN** the user clicks "Add the first task"
- **THEN** the new task dialog opens

#### Scenario: Only cancelled tasks
- **WHEN** a project's only task is cancelled
- **THEN** the board shows the columns with that task in Closed, not "No tasks in <project> yet"

## REMOVED Requirements

### Requirement: Closing a published task
**Reason**: the factory closes a task by itself once its pull request is merged (see `pull-request-review`); the board no longer offers "Close if merged".
**Migration**: a task the factory could not close (blocked in merging) is closed from its task screen's box, which still offers "Close if merged".
