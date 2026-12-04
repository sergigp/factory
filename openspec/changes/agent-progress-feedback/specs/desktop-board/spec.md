## MODIFIED Requirements

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; other blocked → blocked; backlog → start; ready-to-build → plan; published → merge; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, blocked, plan, not-ready or agent-idle.

#### Scenario: Blocked with questions
- **WHEN** a task is blocked and has 2 open questions and findings to decide
- **THEN** its need is questions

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

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, blocked, plan, agent, not-ready, agent-idle, queued, paused, merge or start
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Pull request is open. Review and merge it on GitHub.", "Not started"

#### Scenario: Idle with a problem
- **WHEN** a task's need is agent-idle and it has a `problem` P
- **THEN** its status reads "Waiting on you: P"

#### Scenario: Agent at work for a while
- **WHEN** an agent has been building a task for 23 minutes (its `agent_started_at`)
- **THEN** its status reads "Agent is building · 23 min"

### Requirement: Task cards
Each card SHALL show the task's description as a button that opens the task screen. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line and the time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent has been building a task for 1 hour and 5 minutes
- **THEN** its card shows "Agent is building · 1 h 05 min" and offers no button

#### Scenario: Start planning from the board
- **WHEN** the user clicks "Start planning" on a backlog card
- **THEN** the app asks the factory to plan the task and the card moves to Planning when the board updates
- **AND** a refusal is shown in the refusal banner

#### Scenario: Start planning in a project that is not ready
- **WHEN** the project on screen is not ready
- **THEN** every backlog card's "Start planning" button is disabled, its title reads "The project is not ready", and clicking it sends nothing

## ADDED Requirements

### Requirement: Elapsed time
The app SHALL say for how long something has lasted as "<1 min" under a minute, "<n> min" under an hour and "<h> h <mm> min" otherwise, minutes padded to two digits, refreshed every 30 seconds. An agent whose `agent_started_at` is not known SHALL be said without an elapsed time.

#### Scenario: Over an hour
- **WHEN** an agent started 1 hour and 5 minutes ago
- **THEN** its elapsed time reads "1 h 05 min"

#### Scenario: Start not known
- **WHEN** an agent runs a building task whose `agent_started_at` is null
- **THEN** its status reads "Agent is building"
