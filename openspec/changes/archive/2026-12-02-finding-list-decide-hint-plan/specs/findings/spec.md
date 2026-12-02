# Spec Delta

## MODIFIED Requirements

### Requirement: Listing findings
The system SHALL list a task's findings in any phase with `factory finding list <task>`,
worst severity first (`critical`, `high`, `medium`, `low`), then by id, returning `slug`,
`open` and `findings` (each with `id`, `severity`, `category`, `location`, `summary`,
`status`, `risk`, `recommendation`, null when absent). A missing task SHALL fail with
`not-found`.

#### Scenario: Ordering
- **WHEN** a task has `F1` low, `F2` critical, `F3` high and `F4` high
- **THEN** they are listed `F2`, `F3`, `F4`, `F1`

#### Scenario: Plain-text listing
- **WHEN** the list is printed as text
- **THEN** the first line is `<slug>  <count>` with count `no findings`, `1 finding, open`, `1 finding, none open`, `<n> findings, none open` or `<n> findings, <k> open`
- **AND** each finding shows id, severity, category, status and location in padded columns, then its summary indented
- **AND** a `needs-decision` finding adds `risk: <risk>; recommended: <decision>`

#### Scenario: How to decide
- **WHEN** any finding needs a decision
- **THEN** the last line reads `  decide:  factory answer <slug> F<n>=<fix|leave|plan> …` with one entry per such finding
