# Spec Delta

## MODIFIED Requirements

### Requirement: Human decisions on findings
The system SHALL let a human decide findings with `factory answer <task>
F<n>=<fix|leave|plan>...`, only while the task is in `verification`. A decision SHALL move
`needs-decision` or `left` to `to-fix` (fix) or `plan-gap` (plan), and `needs-decision` to
`left` (leave); any other combination SHALL be refused. A finding id given more than once
SHALL be refused. If any decision or answer in the call is invalid, nothing SHALL be
recorded.

#### Scenario: Decide all and resume
- **WHEN** a task blocked in verification has `F2` and `F3` needing decisions and a human runs `factory answer t F2=fix "keep the fix" F3=leave small`
- **THEN** `F2` becomes `to-fix` and `F3` becomes `left`
- **AND** the task resumes in verification with history `answered`, note `F2=fix, F3=leave; keep the fix small` and comment `keep the fix small`

#### Scenario: Decision that changes nothing
- **WHEN** a human decides `F3=leave` on a `left` finding, or any decision on a `fixed` one
- **THEN** it fails with code `nothing-to-decide` and message `F3 is left, so that decision changes nothing`

#### Scenario: Unknown finding
- **WHEN** a human decides `F9=fix` and `F9` does not exist
- **THEN** it fails with code `finding-not-found` and message `finding 'F9' not found`

#### Scenario: Outside verification
- **WHEN** a human decides `F1=fix` on a task in publishing
- **THEN** it fails with code `not-in-verification`

#### Scenario: Same finding twice
- **WHEN** a human runs `factory answer t F1=fix F1=plan` on a task in verification with `F1` left
- **THEN** it fails with code `invalid-input` and message `F1 is given more than once`
- **AND** `F1` stays left and no history is added

### Requirement: Task stays blocked while decisions are pending
When findings still wait for a decision after the call, the system SHALL record the
decisions given, keep the task blocked, and add history `decided` with the decisions as
note. When no decision is given and findings wait, it SHALL refuse with
`decisions-pending`, recording nothing. Findings SHALL only wait for a decision while the
task is in `verification`, the only phase that takes decisions: a task blocked in another
phase resumes regardless of them.

#### Scenario: Partial decision
- **WHEN** `F1` and `F2` need decisions and a human runs `factory answer t F1=leave`
- **THEN** `F1` becomes `left`, `F2` still needs a decision, and the task stays blocked with history `decided`
- **AND** the reply shows `findings_awaiting_decision: 1`

#### Scenario: Comment while decisions are pending
- **WHEN** `F2` and `F3` wait for a decision and a human runs `factory answer t fix both`
- **THEN** it fails with code `decisions-pending` and message `F2, F3 wait(s) for a decision: factory answer <slug> F2=<fix|leave|plan> F3=<fix|leave|plan>`

#### Scenario: Blocked outside verification
- **WHEN** a task blocked in planning by a plan gap still has `F1` needing a decision and a human runs `factory answer t close the gap`
- **THEN** the task resumes in planning with comment `close the gap` and `F1` still needs a decision

### Requirement: Overruling findings on a task that is not blocked
The system SHALL accept decisions on a task in `verification` that is not blocked, without
resuming or blocking it, recording history `decided`; this is how a human overrules a
finding the agent left. Such a call SHALL take decisions only: a question answer in it is
refused with `not-blocked` (see `questions`). A comment given with the decisions SHALL
replace the task's comment; without one the previous comment SHALL be kept.

#### Scenario: Overrule left findings
- **WHEN** a task in verification (not blocked) has `F1` and `F2` left and a human runs `factory answer t F1=fix F2=plan`
- **THEN** `F1` becomes `to-fix`, `F2` becomes `plan-gap`, and the task records `decided` with note `F1=fix, F2=plan`

#### Scenario: New comment replaces the old
- **WHEN** the task's comment is `keep the fix small` and a human runs `factory answer t F1=fix and add a test`
- **THEN** the note is `F1=fix; and add a test` and the comment becomes `and add a test`

#### Scenario: An answer with the decisions
- **WHEN** a task in verification (not blocked) has `F1` left and `Q2` open and a human runs `factory answer t F1=fix Q2=b`
- **THEN** it fails with code `not-blocked` and `F1` stays left
