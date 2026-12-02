# Spec Delta

## MODIFIED Requirements

### Requirement: Question statuses
A question SHALL have one of the statuses `open` (waits for a human), `answered` (a human
answered it) or `defaulted` (left to the agent's recommendation by an earlier version of the
factory; never written any more, still read and listed). Only an `open` question SHALL
accept an answer.

#### Scenario: Answering a question that is not open
- **WHEN** a human answers `Q1` which is `answered`
- **THEN** it fails with code `question-not-open` and message `Q1 is answered, so it cannot be answered again`

#### Scenario: Answering a defaulted question
- **WHEN** a human answers `Q1` which is `defaulted` in an existing `questions.json`
- **THEN** it fails with code `question-not-open` and message `Q1 is defaulted, so it cannot be answered again`

### Requirement: Answering questions
The system SHALL let a human answer a blocked task with `factory answer <task>
[Q<n>=<answer>]... [comment words]...`. An argument whose text before the first `=` is a
valid question id SHALL answer that question with the rest; one whose prefix is a valid
finding id is a decision (see `findings`); any other argument SHALL be a comment word, the
words joined by single spaces. Answers SHALL be stored trimmed: a letter or free text. A
question id given more than once SHALL be refused. If any answer or decision is invalid,
nothing SHALL be recorded.

#### Scenario: Answers with a comment
- **WHEN** a human runs `factory answer t Q2=b "and keep" "Q3= warn = fine, but exit 0 " "it small"` on a task blocked in planning
- **THEN** `Q2` is answered `b` and `Q3` is answered `warn = fine, but exit 0`
- **AND** the task's comment is `and keep it small`

#### Scenario: Empty answer
- **WHEN** a human answers `Q2= `
- **THEN** it fails with code `invalid-input` and message `the answer to Q2 cannot be empty`

#### Scenario: One bad answer stops all
- **WHEN** a human answers `Q2=a Q9=b` and `Q9` does not exist
- **THEN** it fails with code `question-not-found` and message `question 'Q9' not found`
- **AND** `Q2` stays open and the task stays blocked

#### Scenario: Same question twice
- **WHEN** a human runs `factory answer t Q1=a Q1=b` on a task blocked in planning with `Q1` open
- **THEN** it fails with code `invalid-input` and message `Q1 is given more than once`
- **AND** `Q1` stays open, the task stays blocked and no history is added

### Requirement: Answering a task that is not blocked
The system SHALL refuse any question answer on a task that is not blocked with
`not-blocked`, recording nothing, even when finding decisions come with it and before
checking the answers themselves. A call with neither answers nor decisions on a task that
is not blocked SHALL be refused the same way.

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

## ADDED Requirements

### Requirement: Resuming a blocked task once nothing waits
When the task is blocked and, after the call, no question is open and no finding waits for
a decision, the system SHALL resume the task in the same phase with its rounds reset,
record history `answered`, and keep the comment (see "Comment for the resuming agent"). A
comment alone SHALL be enough to resume a task with no open question. No question SHALL
ever be left to the recommendation.

#### Scenario: Every question answered
- **WHEN** a task blocked in planning has `Q1` and `Q2` open and a human runs `factory answer t Q1=b Q2=a write the plan now`
- **THEN** `Q1` is `answered` with `b` and `Q2` with `a`
- **AND** the task resumes in planning, not blocked, with comment `write the plan now`

#### Scenario: History note
- **WHEN** a task resumes from an answer
- **THEN** the history note lists, joined by `, `, decisions as `F<n>=<decision>`, then answers as `Q<n>=<answer>`, followed by `; <comment>` when a comment was given
- **AND** for the previous scenario it is `Q1=b, Q2=a; write the plan now`

#### Scenario: Comment only
- **WHEN** a task blocked by a round cap, with no open question, gets `factory answer t the fixture was stale, try again`
- **THEN** it resumes in its phase with failed rounds reset to 0 and that comment

### Requirement: Comment for the resuming agent
A task that resumes SHALL carry as its comment the one given, or else the one recorded by
a partial answer since the task got blocked. A task that gets blocked SHALL drop its
comment, so an older one never reaches the resuming agent.

#### Scenario: Comment kept from a partial answer
- **WHEN** a task blocked in planning has `Q1` and `Q2` open, a human runs `factory answer t Q1=b keep it small` and then `factory answer t Q2=a`
- **THEN** the task resumes in planning with comment `keep it small`

#### Scenario: Older comment dropped on blocking
- **WHEN** a task resumed with comment `keep it small` gets blocked again with `Q3` open and a human runs `factory answer t Q3=a`
- **THEN** the task resumes with no comment

### Requirement: Task stays blocked while questions are open
When questions would still be open after the call, the system SHALL record the answers and
decisions given, keep the task blocked, replace the task's comment with the one given (or
keep the previous one), and add history `decided` with the answers and decisions as note.
When neither answers nor decisions are given and questions are open, it SHALL refuse with
`questions-pending`, recording nothing.

#### Scenario: Partial answers
- **WHEN** a task blocked in planning has `Q1` and `Q2` open and a human runs `factory answer t Q1=b`
- **THEN** `Q1` is `answered` with `b`, `Q2` stays open, and the task stays blocked with history `decided` and note `Q1=b`
- **AND** the reply shows `open_questions: 1`

#### Scenario: Comment while questions are open
- **WHEN** a task blocked in planning has `Q1` and `Q2` open and a human runs `factory answer t write the plan now`
- **THEN** it fails with code `questions-pending` and message `Q1, Q2 wait(s) for an answer: factory answer t Q1=<answer> Q2=<answer>`
- **AND** both questions stay open and the task stays blocked

#### Scenario: Both questions and findings pending
- **WHEN** a task blocked in verification has `F1` needing a decision and `Q1` open and a human runs `factory answer t just a comment`
- **THEN** it fails with code `decisions-pending`

## REMOVED Requirements

### Requirement: Resuming a blocked task by answer or comment
**Reason**: A blocked task no longer resumes with questions open; open questions are never
marked `defaulted`. Replaced by "Resuming a blocked task once nothing waits" and "Task stays
blocked while questions are open".
**Migration**: Answer every open question (the recommendation's letter is shown by
`factory question list`). Existing `defaulted` questions stay as they are.
