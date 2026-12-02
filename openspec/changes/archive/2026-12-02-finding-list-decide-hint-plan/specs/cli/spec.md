# Spec Delta

## MODIFIED Requirements

### Requirement: Question and finding text
`question list` SHALL print `<slug>  <count>`, each question, then `  answer:  factory answer <slug> Q<n>=<answer>...` for the open ones. `finding list` SHALL print `<slug>  <count>`, each finding, then `  decide:  factory answer <slug> F<n>=<fix|leave|plan>...` for those awaiting a decision; with `--markdown` the verification report (see `findings`). `finding add` SHALL print `recorded <id> (<status>): <summary>`.

#### Scenario: Counts
- **WHEN** a task has 2 questions, 1 open
- **THEN** the first line is `<slug>  2 questions, 1 open` (also `no questions`, `1 question, open`, `<n> questions, none open`; findings likewise)

#### Scenario: Question lines
- **WHEN** an open question has options and a recommendation `a`
- **THEN** it prints `  Q1   [planning, open]`, the question indented 7 spaces, `why: <context>` when given, and each option as `         a) <text>` with `  <- recommended` on the recommended one
