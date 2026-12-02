# Spec Delta

## MODIFIED Requirements

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; other blocked → blocked; backlog → start; ready-to-build → plan; published → merge; else agent if an agent is running, not-ready if its project is not ready, agent-idle if not. A task SHALL count as waiting on the human when its need is questions, findings, blocked, plan, not-ready or agent-idle.

#### Scenario: Blocked with questions
- **WHEN** a task is blocked and has 2 open questions and findings to decide
- **THEN** its need is questions

#### Scenario: Agent's move with no agent
- **WHEN** a building task is not blocked, no agent runs for it and its project is ready
- **THEN** it waits on the human (agent-idle)

#### Scenario: Agent's move in a project that is not ready
- **WHEN** a planning task is not blocked, no agent runs for it and its project is not ready
- **THEN** its need is not-ready and it waits on the human

#### Scenario: Backlog is not waiting
- **WHEN** a task is in the backlog
- **THEN** it is not counted as waiting on the human

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, blocked, plan, agent, not-ready, agent-idle, merge or start
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Pull request is open. Review and merge it on GitHub.", "Not started"

#### Scenario: Idle with a problem
- **WHEN** a task's need is agent-idle and it has a `problem` P
- **THEN** its status reads "Waiting on you: P"

### Requirement: Task cards
Each card SHALL show the task's description as a button that opens the task screen. A closed card SHALL be shown quietly with "Closed <day> <Mon>". A backlog card SHALL show "Added <ago>" and a "Start planning" button, disabled while its project is not ready. Other cards SHALL show the status line and the time since the last update. Waiting cards SHALL be highlighted. Only published cards ("Open pull request", "Close if merged") and backlog cards SHALL offer actions.

#### Scenario: Agent at work
- **WHEN** an agent is building a task
- **THEN** its card shows "Agent is building" and offers no button

#### Scenario: Start planning from the board
- **WHEN** the user clicks "Start planning" on a backlog card
- **THEN** the app asks the factory to plan the task and the card moves to Planning when the board updates
- **AND** a refusal is shown in the refusal banner

#### Scenario: Start planning in a project that is not ready
- **WHEN** the project on screen is not ready
- **THEN** every backlog card's "Start planning" button is disabled, its title reads "The project is not ready", and clicking it sends nothing

### Requirement: Waiting card sentences and moves
Each waiting card SHALL say why it waits and offer the move for its need. "Start agent" SHALL ask the factory to run the task's agent now, a refusal going to the banner; "Open worktree" SHALL open the worktree in VS Code (see `desktop-shell`), a failure shown as a passing notice; every other move SHALL open the task screen.

#### Scenario: Questions
- **WHEN** a task waits on 2 questions
- **THEN** its card says "The planner has 2 questions for you." and offers "Answer 2 questions"

#### Scenario: Findings
- **WHEN** a task waits on 1 finding
- **THEN** its card says "Verification found 1 thing that needs your decision." and offers "Decide"

#### Scenario: Plan
- **WHEN** a task's plan waits for approval
- **THEN** its card says "The plan is written and needs your approval before anything is built." and offers "Review plan"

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

## ADDED Requirements

### Requirement: Project not ready notice
When the project on screen is not ready (see `project-readiness`), the board SHALL show, above the strip and the columns or above the empty project, a warning "This project is not ready: nothing can start in it until it is." followed by one item per entry of its `missing`, in order. A ready project SHALL show no such notice. The notice SHALL follow the board as it is read again.

#### Scenario: Fresh project
- **WHEN** the board shows `yarrtube`, just initialised, with no tasks
- **THEN** the notice lists the 4 undeclared playbooks above "No tasks in yarrtube yet"

#### Scenario: Fixed
- **WHEN** the project becomes ready and the factory sends `changed` for it
- **THEN** the notice disappears without the user doing anything
