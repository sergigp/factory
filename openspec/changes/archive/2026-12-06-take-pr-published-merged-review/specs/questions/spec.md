## MODIFIED Requirements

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
