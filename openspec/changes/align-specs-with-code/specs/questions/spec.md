## MODIFIED Requirements

### Requirement: Answering a task that is not blocked
The system SHALL refuse any question answer on a task that is not blocked with
`not-blocked`, recording nothing, even when finding decisions come with it and before
checking whether the questions are open. A malformed question or finding id, or an unknown
decision word, SHALL be refused with `invalid-input` before that check. A call with
neither answers nor decisions on a task that is not blocked SHALL be refused with
`decisions-pending` while findings wait for a decision (see `findings`), and with
`not-blocked` otherwise.

#### Scenario: Not blocked
- **WHEN** a human runs `factory answer t Q1=a` on a task in building that is not blocked
- **THEN** it fails with code `not-blocked` and message `task is not blocked`
- **AND** `Q1` stays open

#### Scenario: Answers alongside decisions
- **WHEN** a task in verification that is not blocked has `F1` left and `Q2` open and a human runs `factory answer t F1=fix Q2=b`
- **THEN** it fails with code `not-blocked` and message `task is not blocked`
- **AND** `F1` stays left, `Q2` stays open and no history is added

#### Scenario: Not blocked comes first
- **WHEN** a human runs `factory answer t Q1=a` on a task that is not blocked and whose `Q1` is `answered`
- **THEN** it fails with code `not-blocked`, not `question-not-open`

#### Scenario: Invalid input comes before not blocked
- **WHEN** a human runs `factory answer t F1=maybe` on a task that is not blocked
- **THEN** it fails with code `invalid-input`, not `not-blocked`

#### Scenario: Nothing given while findings wait
- **WHEN** a task in verification that is not blocked has `F2` waiting for a decision and a human runs `factory answer t looks fine`
- **THEN** it fails with code `decisions-pending`, not `not-blocked`
- **AND** no history is added
