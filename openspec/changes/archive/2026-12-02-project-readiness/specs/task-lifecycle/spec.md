# Spec Delta

## MODIFIED Requirements

### Requirement: Start planning
`factory plan <task>` SHALL move a task from `backlog` to `planning` with history event `started`, create the task's worktree and branch from the project's base branch (see `worktrees-and-pull-requests`) and record the worktree path on the task. It SHALL be refused with `project-not-ready` (see `project-readiness`) before any worktree or branch is created when the project is not ready. On any failure the task SHALL stay unchanged.

#### Scenario: Plan a backlog task
- **WHEN** a human runs `factory plan add-due-dates` on a backlog task
- **THEN** the task is in `planning`, its `worktree` is set, its `branch` is `add-due-dates`, and it waits on `agent`

#### Scenario: Plan a task not in backlog
- **WHEN** the task is in `building`
- **THEN** the command fails with code `illegal-move` and message `cannot plan a task in building`

#### Scenario: Plan a missing task
- **WHEN** no task has that slug
- **THEN** the command fails with code `not-found` and message `task '<slug>' not found`

#### Scenario: Plan without config
- **WHEN** the project has no factory config
- **THEN** the command fails with code `not-initialised`

#### Scenario: Plan in a project that is not ready
- **WHEN** a human runs `factory plan` on a backlog task of `yarrtube`, whose config declares no playbook
- **THEN** the command fails with `project-not-ready` "project 'yarrtube' is not ready: …"
- **AND** the task is still in `backlog`, and no worktree or branch was created

### Requirement: Approve a plan
`factory build <task>` SHALL move a task from `ready-to-build` to `building` with history event `approved`. If the task has been in `building` before, its note (the revised-plan note) SHALL be carried into `building`; otherwise the note SHALL be cleared. It SHALL be refused with `project-not-ready` (see `project-readiness`) when the project is not ready.

#### Scenario: Approve a first plan
- **WHEN** a human runs `factory build` on a task in `ready-to-build` that was never built
- **THEN** the task moves to `building` with no note

#### Scenario: Approve a plan revised after building
- **WHEN** the task was in `building` before and its note is `plan revised after: <reason>`
- **THEN** the task moves to `building` and keeps that note

#### Scenario: Plan not ready
- **WHEN** the task is in `planning`
- **THEN** the command fails with code `illegal-move` and message `cannot build a task in planning`

#### Scenario: Approve in a project that is not ready
- **WHEN** a human runs `factory build` on a task in `ready-to-build` and `gh` is not logged in
- **THEN** the command fails with `project-not-ready` and the task stays in `ready-to-build`

### Requirement: Task view shape
Every reply that shows a task SHALL be a JSON object with `slug`, `description`, `phase`, `blocked`, `failed_gates`, `round_cap`, `reported`, `pull_request_url`, `worktree`, `branch`, `waits_on`, `agent_running`, `open_questions`, `findings_awaiting_decision`, `note`, `comment`, `failed_checks`, `problem`, `next_steps` and `updated_at`; `task_dir`, `playbook`, `playbook_problem` and `plan` SHALL appear only when set. `problem` SHALL be the problem the scheduler recorded for the task (see `scheduler`, "Tasks that cannot start"), or null. A command's reply SHALL reflect the task as stored after it.

#### Scenario: View after a command
- **WHEN** `factory build` succeeds
- **THEN** the reply is the task view with `phase` `building`, `waits_on` `agent` and the building report commands as next steps

#### Scenario: Problem of the last run
- **WHEN** the scheduler recorded "task 'a-nowhere' has no worktree to work in" for `a-nowhere`, and a client reads the task or the board
- **THEN** the task's `problem` is that message, and `factory status a-nowhere` shows a line "problem: task 'a-nowhere' has no worktree to work in"

#### Scenario: No problem
- **WHEN** the scheduler has no problem recorded for a task, also when its project is not ready
- **THEN** the task's `problem` is null

### Requirement: Lifecycle error codes
The lifecycle verbs SHALL fail without changing the task, with `{ "error": <message>, "code": <code> }` and one of: `invalid-input`, `not-found`, `already-exists`, `illegal-move`, `blocked`, `work-would-be-lost`, `pull-request-not-merged`, `not-initialised`, `project-not-ready`, or `internal` for a storage, git or GitHub failure, whose message carries its causes.

#### Scenario: Error shape
- **WHEN** `factory plan` is run on an unknown task with `--json`
- **THEN** the error is `{"error":"task 'add-due-dates' not found","code":"not-found"}`

#### Scenario: Cancel needs a config to look for lost work
- **WHEN** a task with a worktree is cancelled without `--force` in a project with no config
- **THEN** the command fails with code `not-initialised`

### Requirement: List every project
`factory list --all [--waiting]` SHALL list the tasks of every project, each project with `name`, `repository`, `readiness` (see `project-readiness`), `tasks` and `error` (set when its tasks cannot be read; the other projects are still listed). Combined with `--project` it SHALL fail with `invalid-input`. As text, a project that is not ready SHALL show "not ready: <missing joined by '; '>" under its name.

#### Scenario: All projects with a project named
- **WHEN** a human runs `factory list --all --project todo-cli`
- **THEN** the command fails with code `invalid-input` and message `--all lists every project; it cannot be combined with --project`

#### Scenario: A project that is not ready
- **WHEN** `yarrtube` declares no playbook and `factory list --all` runs
- **THEN** `yarrtube` is listed with `readiness.ready: false` and its tasks, and the text shows "not ready: no playbook declared for planning; …" under its name

## ADDED Requirements

### Requirement: Capturing a task in a project that is not ready
`add` SHALL NOT check the project's readiness: a task SHALL be added to the backlog of a project that is not ready.

#### Scenario: Add while not ready
- **WHEN** a human adds a task to `yarrtube`, which declares no playbook
- **THEN** the task is created in `backlog`
