## MODIFIED Requirements

### Requirement: Task view shape
Every reply that shows a task SHALL be a JSON object with `slug`, `description`, `phase`, `blocked`, `failed_gates`, `round_cap`, `reported`, `pull_request_url`, `worktree`, `branch`, `waits_on`, `agent_running`, `agent_started_at`, `phase_clock`, `plan_gap`, `open_questions`, `findings_awaiting_decision`, `note`, `comment`, `failed_checks`, `problem`, `next_steps` and `updated_at`; `task_dir`, `playbook`, `playbook_problem` and `plan` SHALL appear only when set. `agent_started_at` SHALL be, while `agent_running` is true, the RFC 3339 time of the task's latest `agent-started` history entry, and null otherwise. `phase_clock` SHALL be null unless the task is in planning, building, verification or publishing; there it SHALL be `{ "seconds": <n>, "since": <RFC 3339 time or null> }`, the time the task has spent in its current phase while not blocked: `seconds` is the whole seconds counted before `since`, and `since` is when the clock last started, null while the task is blocked. The clock SHALL start when the task enters the phase (stopped when it enters blocked, as after a plan gap), stop when the task gets blocked (an agent reports needs-human, the round cap is passed by failed gates or stalled agents, the worktree is missing) and start again when a human answers. It SHALL be derived from the task's history, so a task stored before the field has it. `plan_gap` SHALL be, while the task is blocked by the plan gap that sent it back to planning (its latest phase move is a `plan-gap` entry and `blocked` is still the reason that move set), `{ "from": <the phase it was sent back from>, "reason": <the agent's reason, or null> }`, and null otherwise; it SHALL be derived from the stored task, so a task stored before the field has it. `problem` SHALL be the problem the scheduler recorded for the task (see `scheduler`, "Tasks that cannot start"), or else, for a task whose next move is an agent's while no agent runs it and its project is not ready, the `project-not-ready` message; otherwise null. A command's reply SHALL reflect the task as stored after it.

#### Scenario: View after a command
- **WHEN** `factory build` succeeds
- **THEN** the reply is the task view with `phase` `building`, `waits_on` `agent` and the building report commands as next steps

#### Scenario: Problem of the last run
- **WHEN** the scheduler recorded "task 'a-nowhere' has no worktree to work in" for `a-nowhere`, and a client reads the task or the board
- **THEN** the task's `problem` is that message, and `factory status a-nowhere` shows a line "problem: task 'a-nowhere' has no worktree to work in"

#### Scenario: No problem
- **WHEN** the scheduler has no problem recorded for a task and its project is ready
- **THEN** the task's `problem` is null

#### Scenario: Project not ready
- **WHEN** a planning task of `yarrtube` waits on an agent, no agent runs it, and `yarrtube` declares no playbook for publishing
- **THEN** the task's `problem` is "project 'yarrtube' is not ready: no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: Agent at work
- **WHEN** an agent runs a task whose latest `agent-started` history entry is at 2026-12-03T18:02:00Z
- **THEN** the task's `agent_running` is true and its `agent_started_at` is "2026-12-03T18:02:00+00:00"

#### Scenario: No agent at work
- **WHEN** no agent runs a task that had sessions before
- **THEN** its `agent_started_at` is null

#### Scenario: Phase clock running
- **WHEN** a task entered planning at 2026-01-01T00:01:00Z and has not been blocked since
- **THEN** its `phase_clock` is `{ "seconds": 0, "since": "2026-01-01T00:01:00+00:00" }`

#### Scenario: Phase clock stopped for a human
- **WHEN** a task entered planning at 2026-01-01T00:00:00Z and its agent reported needs-human at 00:10:00
- **THEN** its `phase_clock` is `{ "seconds": 600, "since": null }`, however long it waits

#### Scenario: Phase clock after an answer
- **WHEN** that task is answered at 01:00:00
- **THEN** its `phase_clock` is `{ "seconds": 600, "since": "2026-01-01T01:00:00+00:00" }`

#### Scenario: No phase clock where no agent works
- **WHEN** a task is in ready-to-build
- **THEN** its `phase_clock` is null

#### Scenario: Sent back by a plan gap
- **WHEN** a building agent reports `plan-gap` with reason "the plan must say what an overdue todo is" and `factory advance` moves the task to planning
- **THEN** the task's `plan_gap` is `{ "from": "building", "reason": "the plan must say what an overdue todo is" }`

#### Scenario: Plan gap answered
- **WHEN** a human answers that task
- **THEN** its `plan_gap` is null

#### Scenario: Blocked for another reason after a plan gap
- **WHEN** a task blocked by a plan gap finds its worktree missing
- **THEN** its `plan_gap` is null and `blocked` is the missing-worktree reason
