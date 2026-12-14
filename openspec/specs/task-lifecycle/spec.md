# task-lifecycle Specification

## Purpose
A task is one deliverable that moves through a fixed sequence of phases. This capability covers the phases, the human verbs that move a task (`add`, `plan`, `build`, `feedback`, `close`, `cancel`, `remove`), the blocked state, who a task waits on, its legal next steps, its history, and the `list` and `status` reads. Outcomes, `advance`, gates and round caps are in `phase-gates`; answering is in `questions`; worktree and pull request mechanics are in `worktrees-and-pull-requests`.

## Requirements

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

### Requirement: Task slug format
The system SHALL accept a task slug only if it is at most 50 characters, starts with a lowercase ASCII letter, contains only lowercase ASCII letters, digits and single hyphens, and does not end with a hyphen. Every verb that names a task SHALL refuse any other slug with code `invalid-input` before reading anything.

#### Scenario: Valid slugs
- **WHEN** a slug is `a`, `add-due-dates`, `v2-api` or `x1`
- **THEN** it is accepted

#### Scenario: Invalid slugs
- **WHEN** a slug is empty, `Add`, `add_due`, `add due`, `1-add`, `-add`, `add-`, `add--due`, `../add`, or 51 characters long
- **THEN** the verb fails with code `invalid-input` and message `task slug must be kebab-case, start with a letter and be at most 50 characters: '<slug>'`

### Requirement: Add a task
`factory add <description> [--slug <slug>]` SHALL create a task in `backlog` whose history starts with one `created` entry. The description SHALL be trimmed and MUST NOT be empty. A given slug SHALL be validated; otherwise it SHALL be derived from the description. Creating tasks SHALL be serialised so two concurrent adds cannot both take one slug. The reply SHALL be the new task's view.

#### Scenario: Add with a derived slug
- **WHEN** a human runs `factory add "Add due dates"` in an initialised project
- **THEN** a task `add-due-dates` is created in `backlog`, waiting on `human`, with next step `factory plan add-due-dates`

#### Scenario: Add with a given slug
- **WHEN** a human runs `factory add "Add due dates" --slug due`
- **THEN** the task is created with slug `due`

#### Scenario: Slug taken
- **WHEN** a task `add-due-dates` exists and a human adds another task with that slug
- **THEN** the command fails with code `already-exists` and message `task 'add-due-dates' already exists`

#### Scenario: Empty description
- **WHEN** the description is empty or only whitespace
- **THEN** the command fails with code `invalid-input` and message `task description must not be empty`

#### Scenario: Invalid given slug
- **WHEN** `--slug "Due Dates"` is given
- **THEN** the command fails with code `invalid-input`

#### Scenario: Factory not set up
- **WHEN** the project has no factory config
- **THEN** the command fails with code `not-initialised` and message `the factory is not initialised in this repository; run \`factory init\``

### Requirement: Slug derivation
When no slug is given, the system SHALL transliterate the description to ASCII, lowercase it, split it on every non-alphanumeric character, drop filler words unless every word is filler, and join at most the first 5 remaining words with hyphens, adding a word only if the slug stays within 50 characters.

#### Scenario: Filler words
- **WHEN** the description contains any of: a, an, the, to, of, in, on, at, for, with, without, from, by, and, or, but, so, it, its, this, that, these, those, i, me, my, we, us, our, you, let, lets, please, should, would, could, can, be, is, are, have, has, some, something
- **THEN** those words are left out of the slug

#### Scenario: Filler words skipped
- **WHEN** the description is `Add due dates to tasks, with a filter for overdue ones`
- **THEN** the slug is `add-due-dates-tasks-filter`

#### Scenario: Accented words transliterated
- **WHEN** the description is `Añadir fechas límite: ¡ya!`
- **THEN** the slug is `anadir-fechas-limite-ya`

#### Scenario: Word that does not fit is skipped, not cut
- **WHEN** the description is `Internationalisation of notifications and administration dashboards`
- **THEN** the slug is `internationalisation-notifications-administration`
- **AND** a later word that still fits is taken after a skipped one

#### Scenario: Only filler words
- **WHEN** the description is `Let it be`
- **THEN** the slug is `let-it-be`

#### Scenario: Overlong single word
- **WHEN** the description is one 60-letter word
- **THEN** the slug is its first 50 letters

#### Scenario: No usable words
- **WHEN** the description is `123 !!!`
- **THEN** the add fails with code `invalid-input` and message `cannot derive a slug from '123 !!!'; pass --slug`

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

### Requirement: Send a plan back
`factory feedback <task> <text>` SHALL move a task from `ready-to-build` back to `planning` with history event `feedback`, using the trimmed text as the entry's note and as the task's note. The text MUST NOT be empty.

#### Scenario: Feedback on a plan
- **WHEN** a human runs `factory feedback add-due-dates "split the migration out"` on a task in `ready-to-build`
- **THEN** the task is in `planning`, not blocked, with note `split the migration out`

#### Scenario: Empty feedback
- **WHEN** the text is empty or only whitespace
- **THEN** the command fails with code `invalid-input` and message `feedback must not be empty`, and the task is unchanged

#### Scenario: Feedback outside ready-to-build
- **WHEN** the task is in `building`
- **THEN** the command fails with code `illegal-move` and message `cannot give feedback on a task in building`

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

### Requirement: Cancel a task
`factory cancel <task> [--force]` SHALL move any non-terminal task, blocked or not, to `cancelled` with history event `cancelled`. When an agent of the server is at work on the task, the cancel SHALL first stop it (see `agent-runs`, "Stopping one task's agent", and `scheduler`, "Cancelling a task the scheduler drives"). For a task with a worktree it SHALL then refuse if uncommitted files would be lost unless `--force` and look up the task's pull request, changing nothing in the task if either fails; then remove the worktree with whatever it holds, keeping the branch; then close the open pull request; then record the task. A `backlog` task SHALL be cancelled without touching git or GitHub.

#### Scenario: Cancel keeps the branch
- **WHEN** a human cancels a blocked task in `building` whose worktree is clean
- **THEN** the task is `cancelled`, not blocked, its worktree is removed and its branch is kept

#### Scenario: Cancel while an agent is at work
- **WHEN** a human cancels a task in `planning` whose agent is at work and whose worktree is clean
- **THEN** the agent and every process of its group are stopped before the worktree is removed
- **AND** the task is `cancelled` with no `agent stalled` entry in its history, and its `agent_running` is false once the run has ended

#### Scenario: Uncommitted work
- **WHEN** the worktree has 3 uncommitted files and `--force` is not given
- **THEN** the command fails with code `work-would-be-lost` and message `the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass --force`
- **AND** the task is unchanged

#### Scenario: Forced cancel
- **WHEN** the worktree has uncommitted files and `--force` is given
- **THEN** the task is cancelled and the files are discarded with the worktree

#### Scenario: Worktree already gone
- **WHEN** the task's worktree no longer exists
- **THEN** the task is cancelled

#### Scenario: Pull requests
- **WHEN** the task has an open pull request
- **THEN** cancelling closes it
- **AND** a merged pull request is left alone

#### Scenario: Worktree cannot be removed
- **WHEN** the task has an open pull request and removing its worktree fails
- **THEN** the command fails with code `internal`
- **AND** the task, its worktree and its pull request are unchanged

#### Scenario: Pull request cannot be closed
- **WHEN** removing the worktree succeeds and closing the open pull request fails
- **THEN** the command fails with code `internal`, the worktree is gone and the task stays in its phase
- **AND** running `factory cancel` again closes the pull request and cancels the task

#### Scenario: Cancel a closed task
- **WHEN** the task is `closed`
- **THEN** the command fails with code `illegal-move` and message `cannot cancel a task in closed`

### Requirement: Remove a task record
`factory remove <task>` SHALL delete the task's whole directory `<project home>/tasks/<slug>/` under `FACTORY_HOME` (its record, questions, findings and logs) when the task is in `backlog`, `closed` or `cancelled`, which frees its slug. It SHALL NOT touch worktrees, branches or pull requests. The reply SHALL be `{ "slug", "phase" }` with the phase the task was in, as text `removed <slug>  [<phase>]`.

#### Scenario: Remove a cancelled task
- **WHEN** a human runs `factory remove add-due-dates` on a cancelled task
- **THEN** the reply is `{"slug":"add-due-dates","phase":"cancelled"}` and `tasks/add-due-dates/` no longer exists

#### Scenario: Remove backlog and closed tasks
- **WHEN** the task is in `backlog` or `closed`
- **THEN** it is removed

#### Scenario: Remove a task in flight
- **WHEN** the task is in `building`
- **THEN** the command fails with code `illegal-move` and message `cannot remove a task in building`

#### Scenario: Remove a missing task
- **WHEN** no task has that slug
- **THEN** the command fails with code `not-found`

### Requirement: Entering a phase starts clean
On every move to another phase the system SHALL clear the blocked reason (unless the move itself blocks, see `phase-gates`), reset `failed_gates` to 0, drop any pending reported outcome, clear the human comment, set the note to the move's note or none, and forget the worktree path when the new phase has no worktree. Every move and every in-phase event SHALL update `updated_at`.

#### Scenario: Rounds reset on a move
- **WHEN** a task with 2 failed rounds in `verification` moves to `publishing`
- **THEN** its `failed_gates` is 0 and its `comment` is null

#### Scenario: Worktree path dropped on a terminal move
- **WHEN** a task in `building` is cancelled
- **THEN** its `worktree` is null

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
- **THEN** `factory status` shows the single next step `factory answer add-due-dates F2=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>`

### Requirement: History
The system SHALL append one history entry for every move and every in-phase event, with `at` (RFC 3339), `event`, `from`, `to` (equal when the task stayed) and `note` (nullable). Events SHALL be `created`, `edited`, `started`, `approved`, `auto build`, `feedback`, `reported <outcome>`, `needs-human`, `gate failed`, `done`, `plan-gap`, `answered`, `decided`, `agent started`, `agent stalled`, `worktree missing`, `closed`, `cancelled`, and those of `pull-request-review`: `revise`, `rebased`, `round cap reached`, `route auto`, `route human`, `comment <id> <outcome>`, `ready to merge`, `merge postponed`, `merge failed`, `merged`, `merged outside` and `pull request closed`.

#### Scenario: History of a task
- **WHEN** a task was created, planned and then had a gate fail on `test`
- **THEN** `factory history` lists `created`, `started` and `gate failed` with note `test`, oldest first

#### Scenario: Edited task
- **WHEN** a task was created, edited and then planned
- **THEN** `factory history` lists `created`, `edited` and `started`, oldest first

#### Scenario: A review loop
- **WHEN** a published task got route `auto`, went to revise for a comment, the agent recorded `done` for it and reported done, and the factory merged it
- **THEN** `factory history` lists, after `done` into review, `route auto`, `revise: comments`, `agent started`, `comment r12 done: <note>`, `reported done`, `done` back into review, `ready to merge: route auto` and `merged: squash`

#### Scenario: An auto-build task
- **WHEN** an auto-build task was created, planned, and its planning agent reported done with a passed gate
- **THEN** `factory history` lists `created`, `started`, `agent started`, `reported done` and `auto build` into building, and no `done` into ready-to-build

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory history` fails with code `not-found`

### Requirement: History query
`factory history <task>` SHALL return every entry oldest first as a JSON array, and as text one line per entry: `YYYY-MM-DD HH:MM:SS  [<from>]  <event>[: <note>]`, with `[<from>] -> [<to>]` when the phase changed.

#### Scenario: Text form
- **WHEN** an entry moved the task from `building` to `verification` with note `built`
- **THEN** its line reads `<date> <time>  [building] -> [verification]  done: built`

### Requirement: List tasks
`factory list` SHALL return the project's open tasks (neither closed nor cancelled), ordered by creation time, then slug, each with `agent_running`, `open_questions` and `findings_awaiting_decision`; `factory list --all` SHALL add the project's ended tasks that are not archived. With `--waiting` it SHALL return only the tasks waiting on a human. A task file that cannot be read SHALL be skipped with a warning rather than fail the list.

#### Scenario: Oldest first
- **WHEN** `json-output` was created after `add-due-dates`
- **THEN** `add-due-dates` is listed first

#### Scenario: Only waiting tasks
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, blocked in `building`, `review` waiting for checks, `review` waiting for approval and `closed`
- **THEN** `factory list --waiting` returns the backlog, ready-to-build, blocked and approval-waiting tasks

#### Scenario: Archived left out
- **WHEN** a task was closed two days ago
- **THEN** `factory list` does not list it

#### Scenario: Ended tasks with --all
- **WHEN** a task was closed today
- **THEN** `factory list` does not list it and `factory list --all` does

### Requirement: List text form
As text, `factory list` SHALL print one short row per task as the `cli` capability's "List text" says. An empty list SHALL print `no tasks; add one with \`factory add "<description>"\``, or with `--waiting` `no task is waiting on you`.

#### Scenario: Nothing waiting
- **WHEN** only a closed task exists
- **THEN** `factory list --waiting` prints `no task is waiting on you`

#### Scenario: Running and blocked
- **WHEN** an agent started 4 minutes ago on task 29 "Phone CLI", in planning
- **THEN** its row reads `#29  planning  agent · 4m  Phone CLI`

### Requirement: Task status
`factory status <task>` SHALL return the task view plus `task_dir` (the task's directory under `FACTORY_HOME`), `plan` (the plan's path in the worktree, when the project declares where plans go and the task has a worktree), and in a phase where an agent works `playbook` or `playbook_problem` (see `agent-runs`).

#### Scenario: Status of a missing task
- **WHEN** no task has that slug
- **THEN** the command fails with code `not-found`

#### Scenario: Status with an invalid slug
- **WHEN** the slug is not kebab-case
- **THEN** the command fails with code `invalid-input`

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

### Requirement: Lifecycle error codes
The lifecycle verbs SHALL fail without changing the task, with `{ "error": <message>, "code": <code> }` and one of: `invalid-input`, `not-found`, `already-exists`, `illegal-move`, `blocked`, `work-would-be-lost`, `pull-request-not-merged`, `not-initialised`, `project-not-ready`, or `internal` for a storage, git or GitHub failure, whose message carries its causes.

#### Scenario: Error shape
- **WHEN** `factory plan` is run on an unknown task with `--json`
- **THEN** the error is `{"error":"task 'add-due-dates' not found","code":"not-found"}`

#### Scenario: Cancel needs a config to look for lost work
- **WHEN** a task with a worktree is cancelled without `--force` in a project with no config
- **THEN** the command fails with code `not-initialised`

### Requirement: Capturing a task in a project that is not ready
`add` SHALL NOT check the project's readiness: a task SHALL be added to the backlog of a project that is not ready.

#### Scenario: Add while not ready
- **WHEN** a human adds a task to `yarrtube`, which declares no playbook
- **THEN** the task is created in `backlog`

### Requirement: Edit a backlog task
`factory edit <task> <description>` SHALL replace the description of a task in `backlog` with the one given, trimmed, and reply with the task view. A description that differs from the current one SHALL clear the task's `title`, append a history entry `edited` (from and to `backlog`, note null) and update `updated_at`. A description equal to the current one after trimming SHALL leave the task unchanged. The slug SHALL NOT change. A task in any other phase SHALL be refused.

#### Scenario: Edit a backlog task
- **WHEN** a human runs `factory edit add-due-dates "Add due dates and an overdue filter"` on a backlog task titled "Due dates for todos"
- **THEN** the reply is the task with description `Add due dates and an overdue filter`, `"title": null` and phase `backlog`
- **AND** its history ends with `edited` and its `updated_at` is the time of the edit

#### Scenario: Same description
- **WHEN** the description given equals the task's current one once trimmed
- **THEN** the reply is the task as it was: same title, history and `updated_at`

#### Scenario: Edit a task that started planning
- **WHEN** the task is in `planning`
- **THEN** the command fails with code `illegal-move` and message `cannot edit a task in planning`, and the task is unchanged

#### Scenario: Blank description
- **WHEN** the description given is blank
- **THEN** the command fails with code `invalid-input` and message `task description must not be empty`

#### Scenario: Edit a missing task
- **WHEN** no task has that slug
- **THEN** the command fails with code `not-found`

### Requirement: Build progress in the task view
Every reply that shows a task SHALL carry `plan_progress`. It SHALL be null unless the task is in building, has a worktree, its project declares where plans go, and the plan folder holds a `tasks.md` with at least one checkbox line; then it SHALL be `{ "done": <n>, "total": <n> }`. A checkbox line starts, after optional indentation, with `-` or `*`, a space and `[ ]` (open) or `[x]`/`[X]` (done). A `tasks.md` outside the worktree, through `..` or a link, SHALL be ignored.

#### Scenario: Building task with ticked tasks
- **WHEN** a task in building has a plan whose `tasks.md` holds 5 checkbox lines, 2 of them `- [x]`
- **THEN** its `plan_progress` in `factory list --json`, `factory status --json` and `GET /api/v1/tasks` is `{ "done": 2, "total": 5 }`

#### Scenario: Nested and starred checkboxes
- **WHEN** the `tasks.md` holds `- [x] a`, `  * [X] b`, `  - [ ] c` and a line `[x] d` with no bullet
- **THEN** `plan_progress` is `{ "done": 2, "total": 3 }`

#### Scenario: Task list without checkboxes
- **WHEN** a building task's `tasks.md` has no checkbox line
- **THEN** its `plan_progress` is null

#### Scenario: No tasks file
- **WHEN** a building task's plan folder has no `tasks.md`, or the task has no worktree
- **THEN** its `plan_progress` is null

#### Scenario: Not building
- **WHEN** a task in ready-to-build or verification has a `tasks.md` with checkboxes
- **THEN** its `plan_progress` is null

### Requirement: Changed files in the task status
The status of a task (`factory status --json`, `GET …/tasks/{t}`) SHALL carry `changes`: `{files, insertions, deletions}` the commits of its branch change against its base branch (from where they diverged), uncommitted files left out; a binary file counts as a file with no lines. A task without a worktree SHALL have `changes: null`. Only the status reads it: task lists and the board SHALL carry `changes: null`.

#### Scenario: A branch that changes two files
- **WHEN** a task's branch adds a 3-line file and changes one line of another against its base
- **THEN** its status has `"changes": {"files": 2, "insertions": 4, "deletions": 1}`

#### Scenario: No worktree
- **WHEN** a task in the backlog is shown
- **THEN** its status has `"changes": null`

### Requirement: Archived tasks
A closed or cancelled task SHALL be archived once the time it was closed or cancelled is before the start of the day 6 days before the current day, in the server's local time zone: an ended task stays out of the archive for 7 days, today included. That time SHALL be the time of its latest history entry that moved it into `closed` or `cancelled`. It SHALL be decided on every read from the stored task: nothing is stored, nothing moves the task, and no command archives or restores one.

#### Scenario: Cancelled yesterday
- **WHEN** a task was cancelled yesterday at 23:50 local time
- **THEN** it is not archived

#### Scenario: Cancelled 7 days ago
- **WHEN** on Wednesday a task was cancelled on the Wednesday before at 23:50 local time
- **THEN** it is archived

#### Scenario: Closed 6 days ago
- **WHEN** on Wednesday a task was closed on the Thursday before at 00:05 local time
- **THEN** it is not archived, and it is from the first moment of Thursday

#### Scenario: Cancelled 3 days ago
- **WHEN** on Wednesday a task was cancelled on Saturday at 23:50 local time
- **THEN** it is not archived

#### Scenario: Closed 2 days ago
- **WHEN** on Wednesday a task was closed on Monday at 00:05 local time
- **THEN** it is not archived

#### Scenario: Closed today
- **WHEN** a task was closed today at 00:05 local time
- **THEN** it is not archived

#### Scenario: Never finished
- **WHEN** a task is in `review`, however old it is
- **THEN** it is not archived

#### Scenario: Stored before the archive existed
- **WHEN** a task closed a month ago was stored by an older factory
- **THEN** it is archived, with no change to its file

### Requirement: How an archived task ended
Each archived task SHALL have an `outcome`: `cancelled` for a cancelled task; `closed` for a task closed because its pull request was closed without a merge (its closing history entry is `pull request closed`); `merged` for any other closed task. Its `closed_at` SHALL be the RFC 3339 time it was closed or cancelled.

#### Scenario: Merged by the factory
- **WHEN** an archived task's closing entry is `merged`, `merged outside` or `closed`
- **THEN** its `outcome` is `merged`

#### Scenario: Pull request closed
- **WHEN** an archived task's closing entry is `pull request closed`
- **THEN** its `outcome` is `closed`

### Requirement: Lists leave archived tasks out
`factory list`, `factory list --waiting`, `factory list --all`, `GET /tasks` and every route that answers them SHALL leave archived tasks out. A task closed or cancelled today or in the 6 days before SHALL still be listed by `factory list --all` and by the routes.

#### Scenario: Board after midnight
- **WHEN** one task was cancelled yesterday and one closed today
- **THEN** `factory list --all` lists both

#### Scenario: Board over 3 days
- **WHEN** on Wednesday one task was cancelled on Saturday, one closed on Monday and one closed today
- **THEN** `factory list --all` lists all three

#### Scenario: Board over 7 days
- **WHEN** on Wednesday one task was cancelled on the Wednesday before, one closed on the Thursday before and one closed today
- **THEN** `factory list --all` lists the one closed today and the one closed on Thursday, not the one cancelled on the Wednesday before

#### Scenario: Every project
- **WHEN** a project has a task closed two weeks ago and a backlog task
- **THEN** `GET /tasks` lists only the backlog task under that project

### Requirement: List archived tasks
`factory list --archived` SHALL return `{tasks, counts, more}`: the project's archived tasks, newest `closed_at` first then by slug, each `{slug, number, title, description, outcome, pull_request_url, closed_at, cost_usd, agent_seconds}`, `cost_usd` its cost in dollars and `agent_seconds` its agent time (see `task-usage`). `search` SHALL keep tasks whose title or description contains it, ignoring case and surrounding blanks; `outcome` SHALL keep one outcome. `offset` (default 0) and `limit` (1–200, default 50) SHALL page what is kept.

#### Scenario: Newest first
- **WHEN** one task was cancelled 9 days ago and one merged 8 days ago
- **THEN** the merged one is listed first

#### Scenario: Cost and agent time
- **WHEN** an archived task's agents spent $31.20 over 11400 seconds
- **THEN** its entry has `cost_usd` 31.2 and `agent_seconds` 11400

#### Scenario: Search
- **WHEN** archived tasks are described "Add due dates" and "Remote sync", and `search` is " DUE "
- **THEN** only the first is listed

#### Scenario: Paged
- **WHEN** there are 3 archived tasks and `offset` 1, `limit` 1 are asked for
- **THEN** only the second newest is listed and `more` is true

#### Scenario: Last page
- **WHEN** there are 3 archived tasks and `offset` 2, `limit` 50 are asked for
- **THEN** only the oldest is listed and `more` is false

### Requirement: Archive counts
The archived list's `counts` SHALL be `{all, merged, closed, cancelled}`: how many archived tasks match the `search`, in all and by outcome, whatever `outcome`, `offset` and `limit` are. `more` SHALL say whether tasks kept by `search` and `outcome` lie past the page.

#### Scenario: Counts ignore the outcome
- **WHEN** 2 archived tasks were merged and 1 cancelled, and `outcome` is `cancelled`
- **THEN** one task is listed and `counts` is `{all: 3, merged: 2, closed: 0, cancelled: 1}`

#### Scenario: Counts follow the search
- **WHEN** only one of those tasks matches `search`
- **THEN** `counts.all` is 1

### Requirement: Archived list refusals
The archived list SHALL fail with `invalid-input` and change nothing for a `limit` outside 1–200 ("limit must be between 1 and 200, not <n>"), an unknown `outcome` ("unknown outcome '<value>'; expected one of: merged, closed, cancelled") or an unknown `sort` ("unknown sort '<value>'; expected one of: newest, cost, longest").

#### Scenario: Limit zero
- **WHEN** the archived list is asked for with `limit` 0
- **THEN** it fails with `invalid-input` "limit must be between 1 and 200, not 0"

#### Scenario: Unknown outcome
- **WHEN** the archived list is asked for with `outcome` `lost`
- **THEN** it fails with `invalid-input` "unknown outcome 'lost'; expected one of: merged, closed, cancelled"

#### Scenario: Unknown sort
- **WHEN** the archived list is asked for with `sort` `cheapest`
- **THEN** it fails with `invalid-input` "unknown sort 'cheapest'; expected one of: newest, cost, longest"

### Requirement: Archived in the task view
Every task view SHALL carry `archived`, true for an archived task and false otherwise. `factory status` SHALL answer for an archived task as for any other.

#### Scenario: Status of an archived task
- **WHEN** `factory status remote-sync` runs for a task cancelled last week
- **THEN** the task view has `phase` `cancelled` and `archived` true

#### Scenario: Status of a task done today
- **WHEN** `factory status pin-todos` runs for a task closed today
- **THEN** its `archived` is false

### Requirement: Archive sort
The archived list SHALL take `sort`: `newest` (the default) lists newest `closed_at` first; `cost` lists the highest cost first; `longest` lists the most agent time first. Ties SHALL fall back to newest `closed_at` first, then slug. Search, outcome, counts and paging SHALL work the same under every sort.

#### Scenario: Most expensive first
- **WHEN** archived tasks cost $5, $40 and $12 and `sort` is `cost`
- **THEN** they are listed $40, $12, $5

#### Scenario: Longest first
- **WHEN** archived tasks took 600, 11400 and 3000 agent seconds and `sort` is `longest`
- **THEN** they are listed 11400, 3000, 600

#### Scenario: Tie
- **WHEN** two archived tasks both cost $5 and `sort` is `cost`
- **THEN** the one closed later is listed first

### Requirement: Archive stats
The project's archive stats SHALL be `{tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase}` over the tasks closed or cancelled since the server's local midnight 29 days before today, today included. `tasks_merged` counts those whose outcome is `merged`; `spent_usd` sums their cost, cancelled and closed ones included; `cost_by_phase` is `{planning, building, verification, publishing, review}` in dollars summed over them.

#### Scenario: Last 30 days
- **WHEN** within 30 days 2 tasks merged costing $20 and $30, 1 was cancelled costing $4, 1 merged today costing $6, and one merged 40 days ago costing $100
- **THEN** `tasks_merged` is 3 and `spent_usd` is 60

#### Scenario: Cost by phase
- **WHEN** the only task in the window spent $3 planning, $10 building and $1 in revise
- **THEN** `cost_by_phase` is `{"planning": 3, "building": 10, "verification": 0, "publishing": 0, "review": 1}`

#### Scenario: Task in flight
- **WHEN** a task in building spent $8 this week
- **THEN** it counts in none of the stats

#### Scenario: Ended today
- **WHEN** a task merged today, so is not archived yet
- **THEN** it counts in the stats

### Requirement: Archive stats medians
`median_agent_seconds` and `median_cost_usd` SHALL be the medians of the agent time and of the cost of every task in the stats' window, whatever its outcome: the middle value, or with an even count the mean of the two middle ones (agent seconds rounded down to a whole second). With no task in the window both SHALL be null.

#### Scenario: Odd count
- **WHEN** the window holds tasks of 600, 9600 and 3000 agent seconds costing $5, $40 and $12
- **THEN** `median_agent_seconds` is 3000 and `median_cost_usd` is 12

#### Scenario: Even count
- **WHEN** the window holds tasks of 600 and 3001 agent seconds costing $5 and $12
- **THEN** `median_agent_seconds` is 1800 and `median_cost_usd` is 8.5

#### Scenario: Nothing ended
- **WHEN** no task ended in the last 30 days
- **THEN** the stats are `{"tasks_merged": 0, "spent_usd": 0, "median_agent_seconds": null, "median_cost_usd": null, "cost_by_phase": {…every phase 0}}`

### Requirement: History details
A history entry SHALL carry an optional `details` object next to `note`, with a `kind`, only for `agent stalled` and `needs-human` entries (see "Details of a stalled agent" and "Details of a stop for a human"). Every other entry SHALL have no `details`. An entry stored without `details` SHALL read as having none, and `details` SHALL be left out of a stored entry that has none.

#### Scenario: Stored before details
- **WHEN** a task file's history entries have no `details` field
- **THEN** the task reads as before and its entries have no `details`

#### Scenario: Other events
- **WHEN** a task is started
- **THEN** its `started` entry has no `details`

### Requirement: Details of a stalled agent
An `agent stalled` entry SHALL have `details` `{"kind": "agent-stalled", "exit": <how the session ended>}`: `failed` when the agent exited with a non-zero status, `killed` when a signal killed it, `timed-out` when it ran out of time and was stopped, `ended` otherwise.

#### Scenario: Agent crashed
- **WHEN** a building agent exits with status 1 without reporting an outcome
- **THEN** the task's `agent stalled` entry has `details` `{"kind": "agent-stalled", "exit": "failed"}` and its note is unchanged

#### Scenario: Agent timed out
- **WHEN** a verification agent runs out of time and is stopped without reporting an outcome
- **THEN** the `agent stalled` entry has `details` `{"kind": "agent-stalled", "exit": "timed-out"}`

### Requirement: Details of a stop for a human
A `needs-human` entry SHALL have `details` `{"kind": "waiting", "on": <what the task waits for>}`: `questions` when the task has an open question when the agent reports needs-human, else `findings` when one of its findings awaits a decision, else `other`.

#### Scenario: Waiting on questions
- **WHEN** a planning agent asks two questions and reports `needs-human` with "2 question(s): factory question list add-due-dates --open"
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "questions"}`

#### Scenario: Waiting on findings
- **WHEN** a verification agent records a finding that needs a decision, has no open question, and reports `needs-human`
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "findings"}`

#### Scenario: Waiting on something else
- **WHEN** a publishing agent with no open question and no finding awaiting a decision reports `needs-human` with "CI check 'lint' is red"
- **THEN** the `needs-human` entry has `details` `{"kind": "waiting", "on": "other"}`

### Requirement: Auto build flag
`factory add` SHALL take an auto build choice, off unless asked for, and store it on the task for its whole life; nothing else changes it. Every task view SHALL carry `auto_build` (boolean). A stored task without the field SHALL be read with `auto_build` false and keep it false when saved again.

#### Scenario: Add with auto build
- **WHEN** a human runs `factory add "Add due dates" --auto-build`
- **THEN** the task `add-due-dates` is created in `backlog` as any other, and its view has `auto_build` true

#### Scenario: Add without auto build
- **WHEN** a human runs `factory add "Add due dates"`
- **THEN** the task's view has `auto_build` false

#### Scenario: Task stored before the flag
- **WHEN** a task file written before this change, with no `auto_build`, is read
- **THEN** its view has `auto_build` false

### Requirement: Auto build past ready-to-build
When `advance` moves a task with `auto_build` true from `planning` to `ready-to-build` (a `done` report and a passed gate), the task SHALL instead move from `planning` straight to `building` in one history entry with event `auto build`, never stopping in `ready-to-build`. Its note SHALL be what `factory build` would leave: the revised-plan note when the task was in `building` before, else none. It then waits on `agent`.

#### Scenario: First plan of an auto-build task
- **WHEN** the planning agent of an auto-build task reports `done` and the gate passes
- **THEN** the task is in `building` with no note, waits on `agent`, and its last history entry is `auto build` from `planning` to `building`

#### Scenario: Plan revised after a plan gap
- **WHEN** an auto-build task was sent back from `building` by a plan gap with reason "say what overdue means", a human answered, and planning reports `done` with a passed gate
- **THEN** the task is in `building` with note `plan revised after: say what overdue means`, and its last history entry is `auto build` with that note

#### Scenario: Failed gate
- **WHEN** the planning agent of an auto-build task reports `done` and the gate fails
- **THEN** the task stays in `planning` with the failed gate counted, as any other task

#### Scenario: Questions still stop the task
- **WHEN** the planning agent of an auto-build task reports `needs-human`
- **THEN** the task is blocked in `planning`, waiting on `human`

#### Scenario: Without the flag
- **WHEN** the planning agent of a task with `auto_build` false reports `done` and the gate passes
- **THEN** the task moves to `ready-to-build` with event `done` and waits on `human`

#### Scenario: Scheduler goes on with building
- **WHEN** the scheduler runs an auto-build task's planning and the plan passes its gate
- **THEN** the same run starts the building agent without any human move
