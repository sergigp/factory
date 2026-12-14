## MODIFIED Requirements

### Requirement: Interactive answer
`answer <TASK>` with no answers and no images, on a terminal with fzf (as "Picking the task" requires), SHALL ask each open question in fzf, its id, question and `why:` as the header, its recommended option first marked `(recommended)`, then the other options, then `own answer…`, which prompts for text on stderr; an open-ended question offers its recommendation then `own answer…`. Then each finding awaiting a decision likewise, with `fix`, `leave`, `plan` and `amend`, its recommended decision first marked `(recommended)`. Then it SHALL prompt `comment (enter for none): ` and send everything in one answer.

#### Scenario: Recommended answers
- **WHEN** task 29 has open questions Q1 (recommended `a`) and Q2, the user picks the first entry of each and enters no comment
- **THEN** the server receives `Q1`→`a` and `Q2`→its recommendation, and stdout is `#29 answered Q1, Q2 · planning resumes`

#### Scenario: Own answer
- **WHEN** the user picks `own answer…` on Q1 and types `only on weekdays`
- **THEN** `Q1` is answered `only on weekdays`

#### Scenario: Findings to decide
- **WHEN** task 29 in verification has F2 awaiting a decision, recommended `fix`, and the user picks its first entry
- **THEN** the server receives decision `F2`→`fix`

#### Scenario: Recommended amend
- **WHEN** task 29 in verification has F2 awaiting a decision, recommended `amend`
- **THEN** fzf lists `amend (recommended)` first, then `fix`, `leave` and `plan`, and picking the first entry sends `F2`→`amend`

#### Scenario: Answers given as arguments
- **WHEN** the user runs `factory answer 29 Q1=a "store in UTC"`
- **THEN** nothing is asked and the arguments are sent as "Answer arguments" says
