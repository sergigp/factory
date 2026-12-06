## MODIFIED Requirements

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

### Requirement: Gate error codes
`report`, `advance` and `gate` SHALL fail without changing the task, with one of: `invalid-input`, `not-found`, `invalid-outcome`, `missing-reason`, `risk-not-reportable`, `blocked`, `no-outcome-reported`, `not-initialised`, or `internal` for a check that could not be started although the task's worktree exists, or a storage, git or GitHub failure.

#### Scenario: Invalid slug
- **WHEN** `factory advance ../etc` is run
- **THEN** the command fails with code `invalid-input`

## ADDED Requirements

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
