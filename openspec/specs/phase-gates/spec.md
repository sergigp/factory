# phase-gates Specification

## Purpose
How a phase where an agent works ends: the outcome an agent reports (`factory report`), acting on it (`factory advance`), the objective checks the factory runs itself before a task may leave its phase (the gate, also readable with `factory gate`), round caps, and an agent that ends without reporting. Phases, human verbs and the blocked state are in `task-lifecycle`; answering, which resets rounds, is in `questions`; starting agents is in `agent-runs`.

## Requirements

### Requirement: Outcomes
The system SHALL accept exactly three outcomes: `done`, `plan-gap` and `needs-human`. Any other name SHALL fail with `invalid-input`.

#### Scenario: Unknown outcome
- **WHEN** an agent runs `factory report add-due-dates finished`
- **THEN** the command fails with code `invalid-input` and message `unknown outcome 'finished'; expected one of: done, plan-gap, needs-human`

### Requirement: Transition table
The system SHALL act on outcomes only by this table: `planning` + `done` → `ready-to-build`; `building` + `done` → `verification`; `building` + `plan-gap` → `planning`; `verification` + `done` → `publishing`; `verification` + `plan-gap` → `planning`; `publishing` + `done` → `review`; `revise` + `done` → `review`. `needs-human` SHALL be valid in `planning`, `building`, `verification`, `publishing` and `revise` and never moves the task. Any other pairing SHALL fail with `invalid-outcome`. The moves of `review` and `merging` are the factory's own (see `pull-request-review`).

#### Scenario: Plan gap not valid in planning
- **WHEN** an agent reports `plan-gap` on a task in `planning`
- **THEN** the command fails with code `invalid-outcome` and message `outcome 'plan-gap' is not valid in planning`

#### Scenario: Plan gap not valid in revise
- **WHEN** an agent reports `plan-gap` on a task in `revise`
- **THEN** the command fails with code `invalid-outcome` and message `outcome 'plan-gap' is not valid in revise`

#### Scenario: Needs human where no agent works
- **WHEN** `needs-human` is reported on a task in `review`
- **THEN** the command fails with code `invalid-outcome` and message `outcome 'needs-human' is not valid in review`

#### Scenario: Outcome in a human phase
- **WHEN** `done` is reported on a task in `backlog` or `ready-to-build`
- **THEN** the command fails with code `invalid-outcome`

### Requirement: Report an outcome
`factory report <task> <outcome> [--reason <text>] [--complexity <low|medium|high> --complexity-reason <text> [--deploy-steps] [--manual-rollback]]` SHALL record a `done` or `plan-gap` outcome without moving the task: `reported` shows it, history gains `reported <outcome>` with the trimmed reason as note, and the next step becomes `factory advance <task>`. A new report SHALL replace one not yet acted on. Reporting on a blocked task SHALL fail with `blocked`. The risk flags SHALL be accepted only with `done` in `publishing` or `revise` (code `risk-not-reportable`, message `complexity is reported only with done in publishing or revise; the task is in <phase>`), `--complexity` SHALL be one of `low`, `medium`, `high` (code `invalid-input`, message `unknown complexity '<value>'; expected one of: low, medium, high`), SHALL need a `--complexity-reason` that is not blank (code `invalid-input`, message `--complexity needs --complexity-reason`), and `--complexity-reason`, `--deploy-steps` and `--manual-rollback` SHALL need `--complexity` (code `invalid-input`, message `--complexity-reason, --deploy-steps and --manual-rollback go with --complexity`). When the gate passes, the reported risk SHALL be stored on the task as one entry of its round (`at`, `phase`, `complexity`, `reason`, `deploy_steps`, `manual_rollback`); a report whose gate fails leaves none.

#### Scenario: Report done
- **WHEN** an agent reports `done` on a task in `building`
- **THEN** the task stays in `building` with `reported` `done` and history event `reported done`

#### Scenario: Plan gap with its reason
- **WHEN** an agent reports `plan-gap --reason "no spec for overdue"` in `verification`
- **THEN** the task records `plan-gap` with history note `no spec for overdue`

#### Scenario: Report the risk of a pull request
- **WHEN** a publishing agent reports `done --complexity medium --complexity-reason "new table and its migration" --deploy-steps` and the gate passes
- **THEN** the task is in `review`, its `complexity` is `medium`, and its stored risks end with that round's entry, `deploy_steps` true and `manual_rollback` false

#### Scenario: Risk in building
- **WHEN** an agent reports `done --complexity low --complexity-reason "small"` in `building`
- **THEN** the command fails with code `risk-not-reportable` and the task is unchanged

#### Scenario: Complexity without a reason
- **WHEN** an agent reports `done --complexity low` in `publishing`
- **THEN** the command fails with code `invalid-input` and message `--complexity needs --complexity-reason`

#### Scenario: No complexity reported
- **WHEN** a publishing agent reports `done` with no risk flags and the gate passes
- **THEN** the task is in `review` with `complexity` null, and its route will be `human` (see `pull-request-review`)

### Requirement: Reasons required
`plan-gap` and `needs-human` reports MUST carry a reason that is not empty after trimming; otherwise the command SHALL fail with `missing-reason` and leave the task unchanged.

#### Scenario: Missing or blank reason
- **WHEN** `plan-gap` is reported with no reason or a reason of only spaces
- **THEN** the command fails with code `missing-reason` and message `a plan-gap report needs a reason; pass --reason`

#### Scenario: Needs human without a reason
- **WHEN** `needs-human` is reported with no reason
- **THEN** the command fails with code `missing-reason` and message `a needs-human report needs a reason; pass --reason`

### Requirement: Needs human blocks at once
A `needs-human` report SHALL block the task immediately in its phase, with the reason as the blocked reason and history event `needs-human`, and SHALL discard any outcome reported earlier and not acted on. It SHALL NOT need `advance`.

#### Scenario: Agent asks for a human
- **WHEN** an agent reports `needs-human --reason "which date format?"` in `building`
- **THEN** the task stays in `building`, blocked with `which date format?`, and waits on `human`

#### Scenario: Earlier outcome forgotten
- **WHEN** `done` was reported and not acted on, then `needs-human` is reported
- **THEN** the task is blocked and its `reported` is null

### Requirement: Advance acts on the report
`factory advance <task>` SHALL act on the reported outcome. A `done` outcome SHALL be gated: the gate of the current phase is checked first. A `plan-gap` outcome SHALL NOT be gated: the task SHALL move to `planning` blocked with `plan gap: <reason>`, with history event `plan-gap` and the reason as the task's note.

#### Scenario: Nothing reported
- **WHEN** a task in `building` has no reported outcome
- **THEN** `factory advance` fails with code `no-outcome-reported` and message `no outcome reported in building; run \`factory report\` first`

#### Scenario: Blocked task
- **WHEN** the task is blocked with `plan gap`
- **THEN** `factory advance` fails with code `blocked` and message `task is blocked: plan gap`

#### Scenario: Plan gap goes back to planning for a human
- **WHEN** `plan-gap` with reason `no spec for overdue tasks` was reported in `building`, even with failing build, test and lint
- **THEN** advance runs no checks and the task is in `planning`, blocked with `plan gap: no spec for overdue tasks`, waiting on `human`

### Requirement: Passing gate moves the task
When the gate passes, advance SHALL move the task to the next phase with history event `done` whose note is the report's reason. A task leaving `planning` with a note it entered with (feedback or plan-gap reason) and a report without reason SHALL get note `plan revised after: <note>`. A move from `publishing` to `review` SHALL record the pull request's URL in `pull_request_url` and start the review round count at 0.

#### Scenario: Plan done
- **WHEN** `done` was reported in `planning` and the gate passes
- **THEN** the task moves to `ready-to-build`, waits on `human`, with next steps `factory build add-due-dates` and `factory feedback add-due-dates "<text>"`

#### Scenario: Revised plan
- **WHEN** a task re-planned after feedback `the design has no test plan` reports `done` and the gate passes
- **THEN** it moves to `ready-to-build` with note `plan revised after: the design has no test plan`

#### Scenario: Published with its pull request
- **WHEN** `done` was reported in `publishing` and the pull request is open
- **THEN** the task is in `review` and `pull_request_url` is the pull request's URL

#### Scenario: Revise done
- **WHEN** `done` was reported in `revise` and the gate passes
- **THEN** the task is back in `review`, keeping its revise round count

### Requirement: Failed gate counts a round
When the gate fails, advance SHALL keep the task in its phase, add one to `failed_gates`, discard the reported outcome, and add history event `gate failed` with the failed check names joined by `, ` as note. The task's `failed_checks` SHALL show the note of the latest `gate failed` entry since the task last entered its phase or a human last answered it; when there is none since then, or `failed_gates` is 0, it SHALL be null.

#### Scenario: Building gate fails
- **WHEN** `done` was reported in `building` and checks `tasks done` and `test` fail
- **THEN** the task stays in `building` with `failed_gates` 1, `reported` null, and history `gate failed: tasks done, test`
- **AND** its next steps are the report commands again

#### Scenario: Failed checks after a move
- **WHEN** a task whose last gate failed on `lint` in `building` later moves to `verification`
- **THEN** its `failed_checks` is null

#### Scenario: Agent stalls in the next phase
- **WHEN** a task whose gate failed on `lint` in `building` moves to `verification` and the verification agent ends without reporting
- **THEN** its `failed_gates` is 1 and its `failed_checks` is null

#### Scenario: Agent stalls after a human answered
- **WHEN** a task blocked in `building` after its gate failed on `test` is answered and the building agent then ends without reporting
- **THEN** its `failed_gates` is 1 and its `failed_checks` is null

#### Scenario: Agent stalls after a failed gate in the same phase
- **WHEN** a task's gate failed on `lint` in `building` and the next building agent ends without reporting
- **THEN** its `failed_gates` is 2 and its `failed_checks` is `lint`

### Requirement: Round caps
Failed rounds SHALL be capped per phase: `planning` 2, `building` 2, `verification` 2, `publishing` 1, `revise` 2; other phases have no cap (`round_cap` null). A round is a failed gate or an agent that ended without reporting. When a round makes `failed_gates` exceed the cap, the task SHALL be blocked in its phase. The count SHALL reset when the task changes phase and when a human answers it (see `questions`). The review ⇄ revise loop has its own cap (see `pull-request-review`).

#### Scenario: Third failed building gate
- **WHEN** a task in `building` with `failed_gates` 2 fails its gate on `test`
- **THEN** `failed_gates` is 3, the task is blocked with `round cap reached in building; gate failed: test`, and its only next step is `factory answer add-due-dates`

#### Scenario: Second failed publishing gate
- **WHEN** a task in `publishing` with `failed_gates` 1 fails `pull request open`
- **THEN** it is blocked with `round cap reached in publishing; gate failed: pull request open`

#### Scenario: Third failed revise gate
- **WHEN** a task in `revise` with `failed_gates` 2 fails `comments answered`
- **THEN** it is blocked with `round cap reached in revise; gate failed: comments answered`

#### Scenario: Rounds reset on the next phase
- **WHEN** a task in `verification` with `failed_gates` 2 passes its gate
- **THEN** it is in `publishing` with `failed_gates` 0

#### Scenario: Text form of the count
- **WHEN** a task in `building` has `failed_gates` 2
- **THEN** its text status shows `failed gates: 2 (a human is needed at 3)`

### Requirement: Agent ends without reporting
When a phase's agent ends with the task still in the phase, not blocked, nothing reported and no history entry added since it started, the system SHALL count a round with history event `agent stalled` and note `<how it ended> without reporting an outcome; its log is <log path>`. Past the cap the block reason SHALL be `round cap reached in <phase>; <note>`.

#### Scenario: How the agent ended
- **WHEN** the agent ended by itself, exited with status 1, was killed, or ran out of time
- **THEN** the note starts with `the agent ended`, `the agent exited with status 1`, `the agent was killed` or `the agent ran out of time and was stopped`

#### Scenario: Agent times out then fails in publishing
- **WHEN** the publishing agent runs out of time without reporting, then a fresh one exits with status 1 without reporting
- **THEN** the first adds `agent stalled` with `failed_gates` 1
- **AND** the second blocks the task with `round cap reached in publishing; the agent exited with status 1 without reporting an outcome; its log is <path>`

#### Scenario: Report left for the run
- **WHEN** the agent reported `done` and ended without advancing
- **THEN** the run acts on the report as `factory advance` does and counts no stall

#### Scenario: Agent advanced by hand
- **WHEN** the agent ran `factory advance` itself and the gate failed
- **THEN** exactly one round is counted for that session

### Requirement: Gate contents per phase
The factory SHALL check the gate itself; nothing an agent says counts. In order, after `questions answered`: `planning` runs its declared checks; `building` `work committed`, declared checks, `build`, `test`, `lint`; `verification` `work committed`, `findings settled`, declared checks, `build`, `test`, `lint`; `publishing` `pull request open`, declared checks; `revise` `work pushed`, `comments answered`, `findings settled`, declared checks, `build`, `test`, `lint`. Other phases SHALL have no checks, which passes. The gate SHALL pass only if every check passes.

#### Scenario: Verification gate passes
- **WHEN** a task in `verification` has no questions, 1 commit ahead of `main`, no findings, and build, test and lint pass
- **THEN** the checks are `questions answered` (`no questions`), `work committed` (`1 commit(s) ahead of main`), `findings settled` (`no findings`), `build`, `test`, `lint`, all passing

#### Scenario: Revise gate passes
- **WHEN** a task in `revise` has no questions, its worktree is clean at the pull request's head `3f2a1c0`, both comments of the round have an outcome, no findings are open, it declares the revise check `typecheck`, and build, test and lint pass
- **THEN** the checks are `questions answered`, `work pushed` (`3f2a1c0 pushed`), `comments answered` (`2 comment(s) answered`), `findings settled`, `typecheck`, `build`, `test`, `lint`, all passing

#### Scenario: Planning with nothing declared
- **WHEN** the project declares no planning checks
- **THEN** the planning gate is only `questions answered`

#### Scenario: Phase without a gate
- **WHEN** the task is in `backlog`
- **THEN** the gate has no checks and passes

#### Scenario: Gate without config
- **WHEN** a task in `building` is gated in a project with no config
- **THEN** the command fails with code `not-initialised` and message `the factory is not initialised in this repository; run \`factory init\``

### Requirement: Questions answered check
Every gate SHALL include `questions answered`, failing while any question the task asked is open with detail `open: <ids joined by ", ">; report needs-human instead`, and passing with `no questions` or `<n> question(s), none open`.

#### Scenario: Open question fails the gate
- **WHEN** Q1 is answered and Q2 is open
- **THEN** `questions answered` fails with `open: Q2; report needs-human instead`

### Requirement: Work committed check
The `building` and `verification` gates SHALL include `work committed`: it fails with `the task's worktree is missing`, `<n> uncommitted file(s) in <worktree path>`, or `no commits ahead of <base branch>`, and passes with `<n> commit(s) ahead of <base branch>`.

#### Scenario: Uncommitted files
- **WHEN** the worktree has 3 uncommitted files
- **THEN** `work committed` fails with `3 uncommitted file(s) in /worktrees/add-due-dates`

#### Scenario: Nothing committed
- **WHEN** the worktree is clean with 0 commits ahead of `main`
- **THEN** `work committed` fails with `no commits ahead of main`

#### Scenario: Worktree missing
- **WHEN** the task has no worktree
- **THEN** `work committed` fails with `the task's worktree is missing`

### Requirement: Findings settled check
The `verification` gate SHALL include `findings settled`, failing while any finding is `needs-decision`, `to-fix`, `to-amend` or `plan-gap` (see `findings`) with detail `open: <id> (<status>), …`, and passing with `no findings` or `<n> finding(s), none open`.

#### Scenario: Open findings
- **WHEN** F1 is fixed, F2 needs a decision, F3 is to fix and F4 is a plan gap
- **THEN** `findings settled` fails with `open: F2 (needs-decision), F3 (to-fix), F4 (plan-gap)`

#### Scenario: Plan still to amend
- **WHEN** F1 is fixed and F2 is to amend
- **THEN** `findings settled` fails with `open: F2 (to-amend)`

#### Scenario: Settled findings
- **WHEN** every one of 4 findings is `fixed` or `left`
- **THEN** `findings settled` passes with `4 finding(s), none open`

### Requirement: Pull request open check
The `publishing` gate SHALL include `pull request open`, passing with the URL when the task's branch has an open pull request, failing with `<url> is not open` when it is merged or closed, and with `no pull request for branch '<slug>'` when there is none.

#### Scenario: Merged pull request
- **WHEN** the branch's pull request is merged
- **THEN** `pull request open` fails with `<url> is not open` and the task stays in `publishing`

#### Scenario: No pull request
- **WHEN** the branch has no pull request
- **THEN** `pull request open` fails with `no pull request for branch 'add-due-dates'`

### Requirement: Declared checks
A project SHALL be able to declare checks per phase as `[<phase>] checks` (name → shell command) for `planning`, `building`, `verification`, `publishing` and `revise`, and `build`, `test`, `lint` under `[commands]` (see `project-setup`). Declared phase checks SHALL run, and show, in the order they are written in the configuration; `build`, `test`, `lint` SHALL run in that order, only those declared, and only in `building`, `verification` and `revise`. `{task}` in a command SHALL become the task's slug.

#### Scenario: Declared checks with placeholders
- **WHEN** planning declares `plan validates` = `openspec validate {task} --type change` and then `a plan exists` = `test -d openspec/changes/{task}`, and the first fails
- **THEN** the gate shows `questions answered`, then `plan validates` failing with ``` `openspec validate add-due-dates --type change` failed```, then `a plan exists` passing with `test -d openspec/changes/add-due-dates`

#### Scenario: Written order, not name order
- **WHEN** building declares `zeta` then `alpha`, as a table or as an inline table
- **THEN** the building gate runs and shows `zeta` before `alpha`, and `config` lists `building_checks` as `zeta` then `alpha`

#### Scenario: Publishing runs no build commands
- **WHEN** publishing declares `ci green` = `gh pr checks {task}` and `[commands]` declares build, test and lint
- **THEN** the publishing gate is `questions answered`, `pull request open`, `ci green`

### Requirement: Running a check
Each declared check SHALL run with `sh -c` in the task's worktree and pass if it exits with status 0. A passing check's detail SHALL be its command; a failing one's SHALL be ``` `<command>` failed:``` followed by the last 30 lines of its stdout then stderr, or ``` `<command>` failed, printing nothing``` when it printed nothing. When the task's worktree does not exist, the check SHALL NOT be run and SHALL fail with detail `the task's worktree is missing`.

#### Scenario: Failing command output
- **WHEN** a check runs `echo one; echo two >&2; exit 3`
- **THEN** it fails with detail ``` `echo one; echo two >&2; exit 3` failed:``` then `one` and `two` on their own lines

#### Scenario: Passing command
- **WHEN** a check runs `true`
- **THEN** it passes with detail `true`

#### Scenario: Worktree missing
- **WHEN** a task in `building` whose worktree was removed is gated in a project declaring build, test and lint
- **THEN** `factory gate` replies with `passed` false and the checks `questions answered`, then `work committed`, `build`, `test` and `lint`, each of the last four failing with `the task's worktree is missing`

#### Scenario: Advance without a worktree counts a round
- **WHEN** `done` was reported in `planning`, the project declares the planning check `a plan exists`, and the task's worktree was removed
- **THEN** `factory advance` keeps the task in `planning` with `failed_gates` 1 and history `gate failed: a plan exists`

### Requirement: Gate query
`factory gate <task>` SHALL check the gate of the task's current phase without moving the task, counting a round, or needing a reported outcome, and return `{ "slug", "phase", "passed", "checks": [{ "name", "passed", "detail" }] }`. The command SHALL exit with failure when the gate fails (see `cli`).

#### Scenario: Failing gate leaves the task alone
- **WHEN** an agent runs `factory gate` on a task in `building` whose `lint` fails
- **THEN** the reply has `passed` false and lists every check
- **AND** the task's phase, `failed_gates` and history are unchanged

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** `factory gate` fails with code `not-found`

### Requirement: Gate text form
As text the gate SHALL print `<slug>  [<phase>]  gate passes`, `gate fails` or `has no gate`, then one line `  pass  <name>` or `  FAIL  <name>` per check, with every line of a failed check's detail indented beneath it.

#### Scenario: Failing check detail
- **WHEN** `test` fails with a three-line detail
- **THEN** a `FAIL  test` line is followed by the three detail lines, indented

### Requirement: Advance reply
`factory advance` SHALL reply with `{ "slug", "from", "to", "moved", "blocked", "waits_on", "checks", "next_steps" }`, with the gate's checks (empty when none ran) and the task's legal commands after the advance. As text it SHALL print `<slug>  [<from>] -> [<to>]` or `<slug>  stays in [<from>]: gate failed`, the checks, any `blocked:` reason, `now: in <to>, the next move is <whose>` after a move, and the next steps. It SHALL exit with failure when the task did not move (see `cli`).

#### Scenario: Task stays
- **WHEN** the building gate fails on `test`
- **THEN** the reply has `moved` false and `from` and `to` `building`

#### Scenario: Task moves
- **WHEN** the building gate passes
- **THEN** the text shows `add-due-dates  [building] -> [verification]` and `now:          in verification, the next move is the agent's that works this phase`

### Requirement: Gate error codes
`report`, `advance` and `gate` SHALL fail without changing the task, with one of: `invalid-input`, `not-found`, `invalid-outcome`, `missing-reason`, `risk-not-reportable`, `blocked`, `no-outcome-reported`, `not-initialised`, or `internal` for a check that could not be started although the task's worktree exists, or a storage, git or GitHub failure.

#### Scenario: Invalid slug
- **WHEN** `factory advance ../etc` is run
- **THEN** the command fails with code `invalid-input`

### Requirement: Work pushed check
The `revise` gate SHALL include `work pushed`: it fails with `the task's worktree is missing`, `<n> uncommitted file(s) in <worktree path>`, `no pull request for branch '<slug>'`, or `<local head> is not pushed: the pull request is at <its head>` (commits shortened to 7 characters), and passes with `<head> pushed`.

#### Scenario: Commit not pushed
- **WHEN** the worktree is clean at `9e8d7c6` and the pull request's head is `3f2a1c0`
- **THEN** `work pushed` fails with `9e8d7c6 is not pushed: the pull request is at 3f2a1c0`

### Requirement: Comments answered check
The `revise` gate SHALL include `comments answered`, failing while a comment stamped with the current revise round number (never reset, see `pull-request-review`) has no outcome, with detail `unanswered: <ids joined by ", ">`, and passing with `no comments this round` or `<n> comment(s) answered`.

#### Scenario: One left
- **WHEN** `r12` and `c7` are the round's comments and only `r12` has an outcome
- **THEN** `comments answered` fails with `unanswered: c7`

### Requirement: Green gate record
When a gate that includes `build`, `test` or `lint` passes whole, whether checked by `factory advance` or by `factory gate`, and the task's worktree was clean when the gate read it, the factory SHALL record the commit the worktree was at, the phase and the time as the task's last green gate, replacing the earlier one. A failing gate, a gate without those commands, a gate that skipped them and a gate on a worktree with uncommitted files SHALL leave the record as it was. The record SHALL be stored in a new file next to the task's record; a task without that file (every task stored before this change) SHALL have no green gate.

#### Scenario: Advance records the green commit
- **WHEN** a task in `building` reported `done`, its worktree is clean at commit `3f2a1c0…`, and its gate passes
- **THEN** the task's last green gate is that commit, phase `building`, at the time of the gate

#### Scenario: A failing gate records nothing
- **WHEN** a task whose last green gate is commit A is gated at commit B and `test` fails
- **THEN** its last green gate is still commit A

#### Scenario: Planning records nothing
- **WHEN** a task in `planning` passes its gate
- **THEN** it has no green gate recorded

#### Scenario: Task stored before the change
- **WHEN** a task has no green gate file
- **THEN** it has no green gate, and its next gate runs every command

### Requirement: Commands skipped on a green commit
A gate SHALL NOT run `build`, `test` and `lint` when the task's worktree is clean and at exactly the commit of the task's last green gate; each of them SHALL then pass with a detail saying it was skipped and why, naming the commit and the phase of the gate it passed in (for example `skipped: 3f2a1c0 passed the building gate`). Any other commit, or uncommitted files, SHALL run them as before. Every other check of the gate (`questions answered`, `work committed`, `findings settled`, `work pushed`, `comments answered`, declared phase checks) SHALL always run. The gate written to the task's factory log SHALL carry these details, so the log says which commands were skipped and why.

#### Scenario: A verification round that commits nothing
- **WHEN** building's gate passed on commit `3f2a1c0…`, and verification reports `done` with no new commit, no open finding, and the worktree clean
- **THEN** `factory advance` moves the task to `publishing` without running build, test or lint
- **AND** the gate in the task's log shows `build`, `test` and `lint` passing with a detail naming `3f2a1c0` and the building gate

#### Scenario: A new commit runs the full gate
- **WHEN** the task's last green gate is commit A and the worktree is clean at commit B
- **THEN** build, test and lint run

#### Scenario: Uncommitted files run the full gate
- **WHEN** the worktree is at the green commit with 1 uncommitted file
- **THEN** build, test and lint run, and `work committed` fails

#### Scenario: Other checks still run
- **WHEN** a task in `verification` is at its green commit and finding F2 needs a decision
- **THEN** build, test and lint are skipped and the gate fails on `findings settled`

#### Scenario: Declared checks still run
- **WHEN** a task in `building` at its green commit declares the building check `all tasks ticked`
- **THEN** `all tasks ticked` runs, and build, test and lint are skipped

### Requirement: Heavy-work slot for gates
A gate SHALL hold one slot of the machine's heavy-work pool (see `server-runtime` and `cli`'s `factory heavy`) while it runs `build`, `test` and `lint`, waiting while every slot is held by another gate or `factory heavy` run, of any task of any project on the machine. While it waits, the task's status SHALL show `queued_for_slot` true. A gate whose commands are all skipped, or that has none, SHALL take no slot. The other checks SHALL run without a slot. A slot SHALL be freed when the gate's commands end, however the process holding it ends.

#### Scenario: Two gates at once
- **WHEN** the pool has 1 slot, the gate of task A is running its commands, and task B reaches its gate
- **THEN** B's commands do not start until A's end
- **AND** while B waits, `factory status B --json` shows `queued_for_slot` true, and false once B has the slot

#### Scenario: Skipped gate does not wait
- **WHEN** every slot is held and task B's gate skips its commands
- **THEN** B's gate completes without waiting

#### Scenario: Several slots
- **WHEN** the pool has 2 slots and two gates are running their commands
- **THEN** a third gate waits until one of them ends
