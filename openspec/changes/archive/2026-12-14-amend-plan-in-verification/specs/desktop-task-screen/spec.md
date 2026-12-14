## MODIFIED Requirements

### Requirement: Findings panel
The findings panel SHALL be headed "<n> finding(s) need(s) your decision" and show each finding awaiting decision with id, summary, severity, category, its location as a line of code and "At stake: <risk>" when given, offering "Fix it", "Leave it", "Amend plan" (the code is right: the plan is corrected in place and the task stays in verification) and a plan-again choice (the scope must change: the task goes back to planning), the recommendation marked "· recommended" and preselected ("Fix it" without one). An optional comment SHALL be offered. Other findings SHALL be listed under "Already settled · <n>" as the Findings document lists them.

#### Scenario: Settled table
- **WHEN** a task has fixed and left findings
- **THEN** they are listed under "Already settled" each with its id, its severity and status chips ("Fixed", "Left"), its category, its summary and its location as code

#### Scenario: Amend recommended
- **WHEN** a finding awaiting decision recommends `amend`
- **THEN** "Amend plan" is preselected and marked "· recommended"

### Requirement: Sending decisions
The send button SHALL read "Send decisions, plan again" when any decision is the plan-again choice and "Send decisions, resume verification" otherwise (an amend included), and SHALL send every decision with the comment.

#### Scenario: Plan change chosen
- **WHEN** one finding is set to the plan-again choice and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. The task is back in Planning."

#### Scenario: Resume verification
- **WHEN** all findings are fix or leave and the decisions are accepted
- **THEN** the board is shown with "Decisions sent. An agent resumed verification."

#### Scenario: Amend chosen
- **WHEN** one finding is set to "Amend plan" and the decisions are accepted
- **THEN** the decision `amend` is sent for it
- **AND** the board is shown with "Decisions sent. An agent resumed verification."

### Requirement: Findings document
The Findings document SHALL list every finding of the task under "Findings of verification · <n>", one block each: its id, a chip of its severity (red for critical and high, orange for medium, grey otherwise), a chip of its status ("Fixed" green, "Needs your decision" amber, "To fix" blue, a to-amend chip blue (for example "Plan to amend"), "Plan must change" red, "Left" and "Unknown" grey) and its category; then its summary (15px); then its location as a line of code.

#### Scenario: Decided findings
- **WHEN** a task has 4 findings, all fixed or left, and the user selects Findings
- **THEN** the row reads "4 · all decided" and the document lists the 4, each with its severity and status chips and its location as code

#### Scenario: A finding to amend
- **WHEN** a task has a `to-amend` finding
- **THEN** the document lists it with its to-amend status chip, not as "Unknown"
