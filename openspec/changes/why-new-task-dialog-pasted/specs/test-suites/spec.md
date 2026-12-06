## MODIFIED Requirements

### Requirement: End-to-end scenarios covered
The e2e suite SHALL drive the factory from the board, as a user, against the real server and binary, covering the happy path, findings, live updates and refusals.

#### Scenario: Happy path
- **WHEN** `happy-path.spec.js` runs
- **THEN** a task goes from the backlog through a question, plan approval and the agents' phases to an open pull request, is refused closing before the merge, and is closed after it

#### Scenario: Findings
- **WHEN** `findings.spec.js` runs
- **THEN** a finding decided as fix is fixed and published, and one decided as plan change sends the task back to planning

#### Scenario: Live updates and refusals
- **WHEN** `live-updates.spec.js` and `refusals.spec.js` run
- **THEN** the board follows an agent and another client without a reload; a gate that keeps failing, a refused agent start and a cancel with uncommitted work are each shown in words the user can act on, and a task whose derived name is taken is added under the next free name

#### Scenario: Spec files
- **WHEN** the suite runs
- **THEN** it runs `happy-path.spec.js`, `findings.spec.js`, `live-updates.spec.js` and `refusals.spec.js` from `e2e-tests/tests/`
