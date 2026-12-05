## MODIFIED Requirements

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; blocked with a `plan_gap` → plan-gap; other blocked → blocked; backlog → start; ready-to-build → plan; published → merge; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, limited if the scheduler's `usage_limit_resets_at` is set, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, plan-gap, blocked, plan, not-ready or agent-idle. A task without `plan_gap` (as from a server older than the field) SHALL be read as having none.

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

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers. The line SHALL be in the human's tone for a need that waits on the human, in the agent's tone (blue) only for an agent at work, and in the neutral tone otherwise, a queued task included.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, plan-gap, blocked, plan, agent, not-ready, agent-idle, queued, paused, merge or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: decide how the plan changes", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Pull request is open. Review and merge it on GitHub.", "Not started"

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
