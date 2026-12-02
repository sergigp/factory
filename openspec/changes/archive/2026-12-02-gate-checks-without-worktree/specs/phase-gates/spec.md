## MODIFIED Requirements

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

### Requirement: Gate error codes
`report`, `advance` and `gate` SHALL fail without changing the task, with one of: `invalid-input`, `not-found`, `invalid-outcome`, `missing-reason`, `blocked`, `no-outcome-reported`, `not-initialised`, or `internal` for a check that could not be started although the task's worktree exists, or a storage, git or GitHub failure.

#### Scenario: Invalid slug
- **WHEN** `factory advance ../etc` is run
- **THEN** the command fails with code `invalid-input`
