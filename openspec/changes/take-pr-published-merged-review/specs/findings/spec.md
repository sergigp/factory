## MODIFIED Requirements

### Requirement: Recording a finding
The system SHALL let an agent record a finding with `factory finding add <task> --severity
<s> --category <c> --location <file:line> --summary <text> --status <st> [--risk <text>]
[--recommendation <decision>]`, only while the task is in `verification` or `revise`.
Location and summary SHALL be stored trimmed; a blank `--risk` SHALL be absent. A finding
recorded as `needs-decision` SHALL remember it (`asked_human` true) whatever is decided
later; a finding stored before that field SHALL read it as false. The reply SHALL be the
recorded finding.

#### Scenario: Finding that needs a decision
- **WHEN** an agent records `--severity high --category correctness --location src/todo.rs:42 --summary "done flag not persisted on error" --status needs-decision --risk "changes the error path" --recommendation fix` on a task in verification that already has `F1`
- **THEN** it is recorded as `F2` with those values and `asked_human` true
- **AND** the text reply is `recorded F2 (needs-decision): done flag not persisted on error`

#### Scenario: Finding in revise
- **WHEN** an agent records a `left` finding on a task in revise that has `F1` and `F2`
- **THEN** it is recorded as `F3`

#### Scenario: Outside verification
- **WHEN** an agent records a finding on a task in building
- **THEN** it fails with code `not-in-verification` and message `findings belong to verification or revise; the task is in building`
- **AND** nothing is recorded

## ADDED Requirements

### Requirement: No plan decision in revise
A human SHALL NOT decide `plan` on a finding of a task in `revise` or `review`: a task with
a pull request never goes back to planning. Such a decision SHALL fail with code
`plan-not-allowed` and message `a task in <phase> cannot go back to planning; decide fix
or leave, or record a follow-up`, and nothing SHALL be decided.

#### Scenario: Plan decision refused
- **WHEN** a person answers `F3=plan` on a task blocked in revise
- **THEN** it fails with code `plan-not-allowed` and F3 is unchanged
