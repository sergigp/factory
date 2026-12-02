# Spec Delta

## MODIFIED Requirements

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
