## MODIFIED Requirements

### Requirement: Phases
The system SHALL keep every task in exactly one of these phases, in this order: `backlog`, `planning`, `ready-to-build`, `building`, `verification`, `publishing`, `review`, `revise`, `merging`, `closed`, `cancelled`. `closed` and `cancelled` SHALL be terminal. A stored task whose phase reads `ready-for-development` SHALL be read as `ready-to-build`, and one whose phase reads `published` as `review`. Once a task reached `review` it SHALL only move between `review` and `revise`, on to `merging`, or to `closed` or `cancelled` (see `pull-request-review`).

#### Scenario: Terminal phase refuses every move
- **WHEN** a human runs `plan`, `build`, `feedback`, `close` or `cancel` on a task in `closed` or `cancelled`
- **THEN** the command fails with code `illegal-move` and the task is unchanged

#### Scenario: Legacy phase name
- **WHEN** a stored task record says `"phase": "ready-for-development"`
- **THEN** the task is shown and handled as `ready-to-build`

#### Scenario: Legacy published task
- **WHEN** a stored task record says `"phase": "published"`
- **THEN** the task is shown and handled as `review`

### Requirement: Branch while in flight
A task SHALL have a worktree and a branch named after its slug in every phase except `backlog`, `closed` and `cancelled`, and its view SHALL show `branch` only then.

#### Scenario: Branch shown only while the task has a worktree
- **WHEN** a task is in `planning` through `merging`
- **THEN** its `branch` field is its slug
- **AND** in `backlog`, `closed` and `cancelled` its `branch` is null

### Requirement: Close a published task
`factory close <task>` SHALL move a task from `review` or `merging` to `closed` with history event `closed` only when the task's pull request is merged and its worktree has no uncommitted files, and SHALL then remove its worktree and its branch. The phase SHALL be checked before the pull request, and the pull request before the worktree. It is a person's way to close a task the factory has not closed yet; the factory closes merged tasks by itself (see `pull-request-review`).

#### Scenario: Close after merge
- **WHEN** the task is in `review` and its pull request is merged
- **THEN** the task is `closed`, waits on `nobody`, and its worktree and branch are gone

#### Scenario: Close a task blocked in merging
- **WHEN** the task is blocked in `merging` because its worktree had uncommitted files, a person removed them, and its pull request is merged
- **THEN** `factory close` moves it to `closed`

#### Scenario: Pull request not merged
- **WHEN** the pull request is open, closed unmerged, or missing
- **THEN** the command fails with code `pull-request-not-merged` and message `the pull request of '<slug>' is not merged; merge it first, or drop the task with \`factory cancel <slug>\``
- **AND** the task stays in its phase

#### Scenario: Uncommitted work at close
- **WHEN** the pull request is merged and the worktree has 3 uncommitted files
- **THEN** the command fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit or delete them, then close again`
- **AND** the task stays in its phase and its worktree and branch remain

#### Scenario: Close a task that is not published
- **WHEN** the task is in `building`
- **THEN** the command fails with code `illegal-move` and message `cannot close a task in building`

### Requirement: Blocked state
A task SHALL be blockable only inside `planning`, `building`, `verification`, `publishing`, `review`, `revise` or `merging`, carrying the reason in `blocked`; blocked is not a phase. It SHALL become blocked when its agent reports `needs-human`, when a round cap is exceeded (the review round cap included, see `pull-request-review`), when it enters `planning` after a plan gap (see `phase-gates`), when a run finds its worktree gone, with reason `the task's worktree is missing` (see `agent-runs`), when a merge fails or the close cleanup after a merge finds uncommitted files (see `pull-request-review`). Only `factory answer` SHALL unblock it in place (see `questions`). A stored reason under the legacy key `needs_human` SHALL be read as `blocked`.

#### Scenario: Blocked task refuses a report
- **WHEN** an agent reports `done` on a task blocked with `which date format?`
- **THEN** the command fails with code `blocked` and message `task is blocked: which date format?`

#### Scenario: Blocked task refuses advance
- **WHEN** `factory advance` is run on a blocked task
- **THEN** the command fails with code `blocked`

#### Scenario: Blocked task can be cancelled
- **WHEN** a human cancels a blocked task
- **THEN** the task is `cancelled` and no longer blocked

#### Scenario: Failed merge
- **WHEN** `gh pr merge` refuses the merge of a task in `merging`
- **THEN** the task is in `review`, blocked with `merge failed: <gh's error>`, waiting on `human`

### Requirement: Who the task waits on
Every task view SHALL carry `waits_on`: `nobody` for `closed` and `cancelled`; `human` for a blocked, `backlog` or `ready-to-build` task and for a task in `review` waiting for a person's approval (`waiting_for` `approval`); `pull-request` for any other task in `review` or `merging`, whose next move depends on its pull request and the factory watching it; `agent` otherwise. A task SHALL be waiting on a human exactly in those `human` cases.

#### Scenario: Waits on per situation
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, blocked in `verification`, `review` waiting for checks, `review` waiting for approval, `revise`, `merging`, `closed`, `cancelled`
- **THEN** they wait on `human`, `agent`, `human`, `human`, `pull-request`, `human`, `agent`, `pull-request`, `nobody`, `nobody`

### Requirement: Next steps
Every task view SHALL carry `next_steps`, the full commands legal for the task now, for whoever makes the next move. A task waiting on its agent SHALL list one `factory report <slug> <outcome>` per outcome its phase accepts, in the order `done`, `plan-gap`, `needs-human`, with ` --reason "<why>"` for the last two and, in `publishing` and `revise`, ` --complexity <low|medium|high> --complexity-reason "<why>"` for `done`, or `factory advance <slug>` once an outcome is reported. A task in `revise` with nothing reported SHALL also list `factory comment <slug> <comment-id> <done|question|follow-up|finding> --note "<one line>"` first. A task in `review`, not blocked, SHALL list `factory approve <slug>` when its route is `human`, then `factory route <slug> human` when its route is `auto` or `factory route <slug> auto` when it is `human`. A task in `merging`, not blocked, SHALL list none.

#### Scenario: Next steps per situation
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, `building` with `done` reported, blocked in `verification`, `review` with route `auto`, `review` with route `human`, `closed`, `cancelled`
- **THEN** their next steps are `factory plan add-due-dates`; `factory report add-due-dates done` and `factory report add-due-dates needs-human --reason "<why>"`; `factory build add-due-dates` and `factory feedback add-due-dates "<text>"`; `factory advance add-due-dates`; `factory answer add-due-dates`; `factory route add-due-dates human`; `factory approve add-due-dates` and `factory route add-due-dates auto`; none; none

#### Scenario: Building and verification list every outcome
- **WHEN** a task is in `building` or `verification` with nothing reported
- **THEN** its next steps are `factory report <slug> done`, `factory report <slug> plan-gap --reason "<why>"` and `factory report <slug> needs-human --reason "<why>"`

#### Scenario: Revise
- **WHEN** a task is in `revise` with nothing reported
- **THEN** its next steps are `factory comment <slug> <comment-id> <done|question|follow-up|finding> --note "<one line>"`, `factory report <slug> done --complexity <low|medium|high> --complexity-reason "<why>"` and `factory report <slug> needs-human --reason "<why>"`

#### Scenario: Findings await a decision
- **WHEN** a task is blocked in `verification` and findings F2 and F3 need a decision
- **THEN** `factory status` shows the single next step `factory answer add-due-dates F2=<fix|leave|plan> F3=<fix|leave|plan>`

### Requirement: History
The system SHALL append one history entry for every move and every in-phase event, with `at` (RFC 3339), `event`, `from`, `to` (equal when the task stayed) and `note` (nullable). Events SHALL be `created`, `edited`, `started`, `approved`, `feedback`, `reported <outcome>`, `needs-human`, `gate failed`, `done`, `plan-gap`, `answered`, `decided`, `agent started`, `agent stalled`, `worktree missing`, `closed`, `cancelled`, and those of `pull-request-review`: `revise`, `rebased`, `round cap reached`, `route auto`, `route human`, `comment <id> <outcome>`, `ready to merge`, `merge postponed`, `merge failed`, `merged`, `merged outside` and `pull request closed`.

#### Scenario: History of a task
- **WHEN** a task was created, planned and then had a gate fail on `test`
- **THEN** `factory history` lists `created`, `started` and `gate failed` with note `test`, oldest first

#### Scenario: Edited task
- **WHEN** a task was created, edited and then planned
- **THEN** `factory history` lists `created`, `edited` and `started`, oldest first

#### Scenario: A review loop
- **WHEN** a published task got route `auto`, went to revise for a comment, the agent recorded `done` for it and reported done, and the factory merged it
- **THEN** `factory history` lists, after `done` into review, `route auto`, `revise: comments`, `agent started`, `comment r12 done: <note>`, `reported done`, `done` back into review, `ready to merge: route auto` and `merged: squash`

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory history` fails with code `not-found`

### Requirement: List tasks
`factory list` SHALL return the project's tasks ordered by creation time, then slug, each with `agent_running`, `open_questions` and `findings_awaiting_decision`. With `--waiting` it SHALL return only the tasks waiting on a human. A task file that cannot be read SHALL be skipped with a warning rather than fail the list.

#### Scenario: Oldest first
- **WHEN** `json-output` was created after `add-due-dates`
- **THEN** `add-due-dates` is listed first

#### Scenario: Only waiting tasks
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, blocked in `building`, `review` waiting for checks, `review` waiting for approval and `closed`
- **THEN** `factory list --waiting` returns the backlog, ready-to-build, blocked and approval-waiting tasks

### Requirement: Task view shape
Every reply that shows a task SHALL be a JSON object with `slug`, `description`, `phase`, `blocked`, `failed_gates`, `round_cap`, `reported`, `pull_request_url`, `worktree`, `branch`, `waits_on`, `agent_running`, `agent_started_at`, `phase_clock`, `plan_gap`, `open_questions`, `findings_awaiting_decision`, `note`, `comment`, `failed_checks`, `problem`, `next_steps`, `updated_at`, and the review fields of `pull-request-review` (`route`, `complexity`, `revise_rounds`, `review_round_cap`, `revise_reasons`, `waiting_for`, `comments_waiting`, `follow_up_of`); `task_dir`, `playbook`, `playbook_problem` and `plan` SHALL appear only when set. `agent_started_at` SHALL be, while `agent_running` is true, the RFC 3339 time of the task's latest `agent-started` history entry, and null otherwise. `phase_clock` SHALL be null unless the task is in planning, building, verification, publishing or revise; there it SHALL be `{ "seconds": <n>, "since": <RFC 3339 time or null> }`, the time the task has spent in its current phase while not blocked: `seconds` is the whole seconds counted before `since`, and `since` is when the clock last started, null while the task is blocked. The clock SHALL start when the task enters the phase (stopped when it enters blocked, as after a plan gap), stop when the task gets blocked (an agent reports needs-human, the round cap is passed by failed gates or stalled agents, the worktree is missing) and start again when a human answers. It SHALL be derived from the task's history, so a task stored before the field has it. `plan_gap` SHALL be, while the task is blocked by the plan gap that sent it back to planning (its latest phase move is a `plan-gap` entry and `blocked` is still the reason that move set), `{ "from": <the phase it was sent back from>, "reason": <the agent's reason, or null> }`, and null otherwise; it SHALL be derived from the stored task, so a task stored before the field has it. `problem` SHALL be the problem the scheduler recorded for the task (see `scheduler`, "Tasks that cannot start"), or else, for a task whose next move is an agent's while no agent runs it and its project is not ready, the `project-not-ready` message; otherwise null. A command's reply SHALL reflect the task as stored after it.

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
- **WHEN** a task is in ready-to-build, review or merging
- **THEN** its `phase_clock` is null

#### Scenario: Phase clock in revise
- **WHEN** a task entered revise at 2026-01-01T00:01:00Z and has not been blocked since
- **THEN** its `phase_clock` is `{ "seconds": 0, "since": "2026-01-01T00:01:00+00:00" }`

#### Scenario: Sent back by a plan gap
- **WHEN** a building agent reports `plan-gap` with reason "the plan must say what an overdue todo is" and `factory advance` moves the task to planning
- **THEN** the task's `plan_gap` is `{ "from": "building", "reason": "the plan must say what an overdue todo is" }`

#### Scenario: Plan gap answered
- **WHEN** a human answers that task
- **THEN** its `plan_gap` is null

#### Scenario: Blocked for another reason after a plan gap
- **WHEN** a task blocked by a plan gap finds its worktree missing
- **THEN** its `plan_gap` is null and `blocked` is the missing-worktree reason
