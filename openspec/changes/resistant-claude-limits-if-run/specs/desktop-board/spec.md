## MODIFIED Requirements

### Requirement: What a task waits for
The app SHALL derive each task's need, first match wins: closed or cancelled → nothing; blocked with open questions → questions; blocked with findings awaiting decision → findings; other blocked → blocked; backlog → start; ready-to-build → plan; published → merge; else agent if an agent is running, not-ready if its project is not ready, and otherwise from the scheduler's queue entry for the task (see `scheduler`): agent-idle if it has a problem, paused if it is paused, limited if the scheduler's `usage_limit_resets_at` is set, queued if it is there, agent-idle if it is not there or the scheduler's status cannot be read. A task SHALL count as waiting on the human when its need is questions, findings, blocked, plan, not-ready or agent-idle.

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

#### Scenario: Waiting for the usage limit
- **WHEN** a building task is in the scheduler's queue with no problem, not paused, and the scheduler's `usage_limit_resets_at` is set
- **THEN** its need is limited and it does not wait on the human

### Requirement: Task status line
The app SHALL say where a task stands in one line according to its need. When the task's phase time is known, the line SHALL end with " · <phase time>", the phase time being the task's `phase_clock` `seconds` plus, while its `since` is set, the time since `since`. A task blocked on a human therefore shows a time that does not move until a human answers.

#### Scenario: Status lines
- **WHEN** a task's need is questions, findings, blocked, plan, agent, not-ready, agent-idle, queued, paused, merge or start, and its phase time is not known
- **THEN** its status reads respectively "Waiting on you: <n> question(s)", "Waiting on you: <n> finding(s) to decide", "Waiting on you: <blocked reason>", "Waiting on you: approve the plan", "Agent is planning|building|verifying|opening the pull request" (by phase), "Waiting on you: the project is not ready", "Waiting on you: no agent is running", "Waiting for an agent: <i> of <n> in the queue", "Waiting: the scheduler is paused", "Pull request is open. Review and merge it on GitHub.", "Not started"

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
