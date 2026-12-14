## MODIFIED Requirements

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
