## MODIFIED Requirements

### Requirement: Task view shape
Every reply that shows a task SHALL be a JSON object with `slug`, `description`, `phase`, `blocked`, `failed_gates`, `round_cap`, `reported`, `pull_request_url`, `worktree`, `branch`, `waits_on`, `agent_running`, `agent_started_at`, `open_questions`, `findings_awaiting_decision`, `note`, `comment`, `failed_checks`, `problem`, `next_steps` and `updated_at`; `task_dir`, `playbook`, `playbook_problem` and `plan` SHALL appear only when set. `agent_started_at` SHALL be, while `agent_running` is true, the RFC 3339 time of the task's latest `agent-started` history entry, and null otherwise. `problem` SHALL be the problem the scheduler recorded for the task (see `scheduler`, "Tasks that cannot start"), or else, for a task whose next move is an agent's while no agent runs it and its project is not ready, the `project-not-ready` message; otherwise null. A command's reply SHALL reflect the task as stored after it.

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
