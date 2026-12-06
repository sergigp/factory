# questions Specification

## Purpose
How an agent asks a human something it cannot decide on its own, how those questions are
stored and listed, and how a human answers them with `factory answer`. Covers the question
record, its ids, options and statuses, and how answering (or not) resumes a blocked task.
Blocking itself, gates and phase moves are in `task-lifecycle` and `phase-gates`; finding
decisions taken by the same `answer` command are in `findings`.

## Requirements

### Requirement: Asking a question
The system SHALL let an agent ask a question on a task with `factory question add <task>
--question <text> [--context <text>] [--option <text>]... --recommendation <text>`, and
SHALL record it with status `open`, no answer, and the phase the task is in. Asking SHALL
NOT block or pause the task: the agent reports `needs-human` separately (see
`phase-gates`). Text fields SHALL be stored trimmed; a blank `--context` SHALL be absent.

#### Scenario: Question with options
- **WHEN** an agent asks on a task in `building` with `--option "no-op, exit 0" --option "error, exit 1" --recommendation a`
- **THEN** the question is recorded with phase `building`, status `open`, `answer` null
- **AND** its options are `a) no-op, exit 0` and `b) error, exit 1`
- **AND** the reply is the recorded question

#### Scenario: Open-ended question
- **WHEN** an agent asks without any `--option` and with `--recommendation "keep the current exit codes"`
- **THEN** the question is recorded with no options and that text as its recommendation

#### Scenario: Missing task
- **WHEN** an agent asks on a task that does not exist
- **THEN** it fails with code `not-found` and message `task '<slug>' not found`

### Requirement: Question ids
The system SHALL name each question of a task `Q<n>`, where `n` is one more than the
highest number already taken in that task (starting at `Q1`). Ids SHALL never change or be
reused within a task. A question id SHALL be accepted only as an uppercase `Q` followed by
a positive decimal number without a leading zero or sign.

#### Scenario: Next id after the highest
- **WHEN** a task has questions `Q3` and `Q7` and an agent asks another
- **THEN** the new question is `Q8`

#### Scenario: Malformed ids
- **WHEN** an id such as `q2`, `Q0`, `Q02`, `Q+2`, `Q2a` or `F2` is given where a question id is expected
- **THEN** it fails with code `invalid-input` and message `a question id is Q followed by its number, like Q2: '<value>'`

### Requirement: Question validation
The system SHALL reject an invalid question and record nothing: blank text,
recommendation or option; exactly one option; more than 26 options; a recommendation that
is not one of the option letters when options are given; or a task in a phase where no
agent works (any phase but `planning`, `building`, `verification`, `publishing`, `revise`).

#### Scenario: Blank fields
- **WHEN** the question, the recommendation or one option is blank
- **THEN** it fails with code `invalid-input` and message `a question's text cannot be empty`, `a question's recommendation cannot be empty` or `a question's option cannot be empty` respectively

#### Scenario: Single option
- **WHEN** exactly one `--option` is given
- **THEN** it fails with code `single-option` and message `a question with options needs at least two; with one there is nothing to choose`

#### Scenario: Too many options
- **WHEN** 27 options are given
- **THEN** it fails with code `too-many-options` and message `a question can offer at most 26 options`

#### Scenario: Twenty-six options are allowed
- **WHEN** an agent offers 26 options
- **THEN** they are lettered `a` through `z` and the question is recorded

#### Scenario: Recommendation not among the letters
- **WHEN** an agent offers two options and recommends `c`
- **THEN** it fails with code `unknown-recommendation` and message `the recommendation must be one of the options' letters (a, b): 'c'`
- **AND** no question is recorded

#### Scenario: Asking in revise
- **WHEN** a revise agent asks a question on its task
- **THEN** the question is recorded

#### Scenario: Asking in a phase without an agent
- **WHEN** an agent asks on a task in `review`
- **THEN** it fails with code `not-askable` and message `a task in review cannot ask a human: no agent works in that phase`

### Requirement: Option labels
The system SHALL label options with lowercase letters `a`, `b`, `c`, … in the order they
were given. Each option SHALL be exposed as `{ "key": "<letter>", "text": "<text>" }`.

#### Scenario: Lettering follows order
- **WHEN** options `x`, `y`, `z` are given in that order
- **THEN** their keys are `a`, `b`, `c` respectively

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

### Requirement: Question storage
The system SHALL keep every question a task ever asked in
`<FACTORY_HOME>/<project>/tasks/<slug>/questions.json`, as a pretty-printed JSON array
sorted by id. A task without the file SHALL have no questions. The file SHALL be replaced
atomically (written to a temporary file, then renamed).

#### Scenario: Stored shape
- **WHEN** question `Q1` with context and two options is recorded in `planning`
- **THEN** `questions.json` holds, two-space indented, `[{"id":"Q1","phase":"planning","question":…,"context":…,"options":[{"key":"a","text":…},{"key":"b","text":…}],"recommendation":"a","status":"open","answer":null}]`
- **AND** `context` is omitted when absent

### Requirement: Listing questions
The system SHALL list a task's questions in id order with `factory question list <task>
[--open]`, returning `slug`, `open` (the number of `open` questions) and `questions` (each
with `id`, `phase`, `question`, `context`, `options`, `recommendation`, `status`,
`answer`). `--open` SHALL return only open questions; `open` still counts them. Listing
SHALL work in any phase and fail with `not-found` for a missing task.

#### Scenario: Only open questions
- **WHEN** a task has `Q1` defaulted and `Q2` open and the list is asked with `--open`
- **THEN** the result has `open: 1` and only `Q2`

#### Scenario: Plain-text header
- **WHEN** the list is printed as text
- **THEN** the first line is `<slug>  <count>` where count is `no questions`, `1 question, open`, `1 question, none open`, `<n> questions, none open` or `<n> questions, <k> open`

#### Scenario: Plain-text questions
- **WHEN** the list is printed as text
- **THEN** each question shows `  <id> [<phase>, <status>]`, its text, `why: <context>` when present, and each option as `<key>) <text>` with `  <- recommended` on the recommended one
- **AND** an open-ended open question shows `recommended: <text>`; an answered one shows `answer: <letter>) <option text>` or the free text; a defaulted one shows `left to the recommendation: <recommendation in words>`

#### Scenario: How to answer
- **WHEN** any listed question is open
- **THEN** the last line reads `  answer:  factory answer <slug> Q<n>=<answer> …` with one `Q<n>=<answer>` per open question

### Requirement: Answering questions
The system SHALL let a human answer a blocked task with `factory answer <task>
[Q<n>=<answer>]... [comment words]...`. An argument whose text before the first `=` is a
valid question id SHALL answer that question with the rest; one whose prefix is a valid
finding id is a decision (see `findings`); any other argument SHALL be a comment word, the
words joined by single spaces. Answers SHALL be stored trimmed: a letter or free text. If any
answer or decision is invalid, nothing SHALL be recorded.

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
- **THEN** it fails with code `invalid-input` and message `Q1 is given more than once`: a question id SHALL be given once per call
- **AND** `Q1` stays open, the task stays blocked and no history is added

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
