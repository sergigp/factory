# findings Specification

## Purpose
What verification found in a task's implementation: how an agent records findings, how a
human decides those left to them (fix, leave, plan), how an agent marks fixes done, how
findings are stored and listed, and the markdown verification report for the pull request.
The gate that requires findings to be settled is in `phase-gates`; the `answer` command's
question handling and resuming are in `questions`.

## Requirements

### Requirement: Recording a finding
The system SHALL let an agent record a finding with `factory finding add <task> --severity
<s> --category <c> --location <file:line> --summary <text> --status <st> [--risk <text>]
[--recommendation <decision>]`, only while the task is in `verification` or `revise`.
Location and summary SHALL be stored trimmed; a blank `--risk` SHALL be absent. A finding
recorded as `needs-decision` SHALL remember it (`asked_human` true) whatever is decided
later; a finding stored before that field SHALL read it as false. The reply SHALL be the
recorded finding.

#### Scenario: Finding that needs a decision
- **WHEN** an agent records `--severity high --category correctness --location src/todo.rs:42 --summary "done flag not persisted on error" --status needs-decision --risk "changes the error path" --recommendation fix` on a task in verification that already has `F1`
- **THEN** it is recorded as `F2` with those values and `asked_human` true
- **AND** the text reply is `recorded F2 (needs-decision): done flag not persisted on error`

#### Scenario: Finding in revise
- **WHEN** an agent records a `left` finding on a task in revise that has `F1` and `F2`
- **THEN** it is recorded as `F3`

#### Scenario: Outside verification
- **WHEN** an agent records a finding on a task in building
- **THEN** it fails with code `not-in-verification` and message `findings belong to verification or revise; the task is in building`
- **AND** nothing is recorded

### Requirement: Finding vocabulary
The system SHALL accept exactly these lowercase words: severity `critical`, `high`,
`medium`, `low`; category `plan`, `conventions`, `correctness`, `tests`; status `fixed`,
`needs-decision`, `plan-gap`, `left`, `to-fix`, `to-amend`; decision and recommendation
`fix`, `leave`, `plan`, `amend`. Any other word SHALL fail with `invalid-input`.

#### Scenario: Unknown severity
- **WHEN** an agent records `--severity urgent`
- **THEN** it fails with `invalid-input` and message `unknown severity 'urgent'; expected one of: critical, high, medium, low`

#### Scenario: Unknown decision
- **WHEN** a human decides `F1=maybe`
- **THEN** it fails with `invalid-input` and message `unknown decision 'maybe'; expected one of: fix, leave, plan, amend`

#### Scenario: Amend recommended
- **WHEN** an agent records a `needs-decision` finding with `--recommendation amend` and a risk
- **THEN** it is recorded with recommendation `amend`

### Requirement: Finding validation
The system SHALL reject a finding, recording nothing, when its status is `to-fix` or
`to-amend`; when its status is `needs-decision` without both a non-blank risk and a
recommendation; or when its location or summary is blank. Risk and recommendation SHALL be
optional for every other status.

#### Scenario: Recorded as to-fix
- **WHEN** an agent records `--status to-fix`
- **THEN** it fails with code `recorded-as-to-fix` and message `a finding cannot be recorded as to-fix: only a human's decision makes it so`

#### Scenario: Recorded as to-amend
- **WHEN** an agent records `--status to-amend`
- **THEN** it fails with code `recorded-as-to-fix` and a message saying only a human's decision makes a finding to-amend
- **AND** nothing is recorded

#### Scenario: Needs-decision without risk or recommendation
- **WHEN** an agent records a `needs-decision` finding without `--risk` (or without `--recommendation`)
- **THEN** it fails with code `missing-assessment` and message `a finding that needs a decision must come with --risk and --recommendation`

#### Scenario: Blank location or summary
- **WHEN** the location or summary is blank
- **THEN** it fails with `invalid-input` and message `a finding's location cannot be empty` or `a finding's summary cannot be empty`

#### Scenario: Fixed finding needs no assessment
- **WHEN** an agent records a `fixed` finding without risk or recommendation
- **THEN** it is recorded with neither

### Requirement: Finding ids
The system SHALL name each finding of a task `F<n>`, one more than the highest number taken
in that task (starting at `F1`); ids SHALL never change or be reused, so decisions refer to
them across rounds. A finding id SHALL be accepted only as uppercase `F` followed by a
positive decimal number without leading zero or sign.

#### Scenario: Next id
- **WHEN** a task has `F3` and `F7` and a finding is recorded
- **THEN** it is `F8`

#### Scenario: Malformed id
- **WHEN** `two` is given as a finding id
- **THEN** it fails with `invalid-input` and message `a finding id is F followed by its number, like F2: 'two'`

### Requirement: Finding statuses
A finding SHALL have one of: `fixed` (fixed and committed), `needs-decision` (a human must
choose), `plan-gap` (the plan is wrong), `left` (recorded and not fixed), `to-fix` (a human
decided to fix it and the agent has not yet), `to-amend` (a human decided the plan is to be
corrected in place to match the code and the agent has not yet). A finding SHALL count as
open while it is `needs-decision`, `to-fix`, `to-amend` or `plan-gap`.

#### Scenario: Open count
- **WHEN** a task has findings `fixed`, `needs-decision`, `to-fix` and `left`
- **THEN** its open count is 2

#### Scenario: To-amend is open
- **WHEN** a task has findings `fixed`, `to-amend` and `left`
- **THEN** its open count is 1

### Requirement: Human decisions on findings
The system SHALL let a human decide findings with `factory answer <task>
F<n>=<fix|leave|plan|amend>...`, only while the task is in `verification`. A decision SHALL
move `needs-decision` or `left` to `to-fix` (fix), `plan-gap` (plan) or `to-amend` (amend),
and `needs-decision` to `left` (leave); any other combination SHALL be refused. A finding id
given more than once SHALL be refused. If any decision or answer in the call is invalid,
nothing SHALL be recorded.

#### Scenario: Decide all and resume
- **WHEN** a task blocked in verification has `F2` and `F3` needing decisions and a human runs `factory answer t F2=fix "keep the fix" F3=leave small`
- **THEN** `F2` becomes `to-fix` and `F3` becomes `left`
- **AND** the task resumes in verification with history `answered`, note `F2=fix, F3=leave; keep the fix small` and comment `keep the fix small`

#### Scenario: Amend keeps the task in verification
- **WHEN** a task blocked in verification has `F1` needing a decision and a human runs `factory answer t F1=amend`
- **THEN** `F1` becomes `to-amend`
- **AND** the task resumes in verification, not blocked, with history `answered` and note `F1=amend`

#### Scenario: Overrule a left finding with amend
- **WHEN** a task in verification (not blocked) has `F1` left and a human runs `factory answer t F1=amend`
- **THEN** `F1` becomes `to-amend` and the task records `decided` and stays in verification

#### Scenario: Decision that changes nothing
- **WHEN** a human decides `F3=leave` on a `left` finding, or any decision on a `fixed` one
- **THEN** it fails with code `nothing-to-decide` and message `F3 is left, so that decision changes nothing`

#### Scenario: Amend on a finding already to amend
- **WHEN** a human decides `F1=amend` on a `to-amend` finding
- **THEN** it fails with code `nothing-to-decide` and message `F1 is to-amend, so that decision changes nothing`

#### Scenario: Unknown finding
- **WHEN** a human decides `F9=fix` and `F9` does not exist
- **THEN** it fails with code `finding-not-found` and message `finding 'F9' not found`

#### Scenario: Outside verification
- **WHEN** a human decides `F1=fix` on a task in publishing
- **THEN** it fails with code `not-in-verification`

#### Scenario: Same finding twice
- **WHEN** a human runs `factory answer t F1=fix F1=plan` on a task in verification with `F1` left
- **THEN** it fails with code `invalid-input` and message `F1 is given more than once`
- **AND** `F1` stays left and no history is added

### Requirement: Task stays blocked while decisions are pending
When findings still wait for a decision after the call, the system SHALL record the
decisions given, keep the task blocked, and add history `decided` with the decisions as
note. When no decision is given and findings wait, it SHALL refuse with
`decisions-pending`, recording nothing. Findings SHALL only wait for a decision while the
task is in `verification`, the only phase that takes decisions: a task blocked in another
phase resumes regardless of them.

#### Scenario: Partial decision
- **WHEN** `F1` and `F2` need decisions and a human runs `factory answer t F1=leave`
- **THEN** `F1` becomes `left`, `F2` still needs a decision, and the task stays blocked with history `decided`
- **AND** the reply shows `findings_awaiting_decision: 1`

#### Scenario: Comment while decisions are pending
- **WHEN** `F2` and `F3` wait for a decision and a human runs `factory answer t fix both`
- **THEN** it fails with code `decisions-pending` and message `F2, F3 wait(s) for a decision: factory answer <slug> F2=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>`

#### Scenario: Blocked outside verification
- **WHEN** a task blocked in planning by a plan gap still has `F1` needing a decision and a human runs `factory answer t close the gap`
- **THEN** the task resumes in planning with comment `close the gap` and `F1` still needs a decision

### Requirement: Overruling findings on a task that is not blocked
The system SHALL accept decisions on a task in `verification` that is not blocked, without
resuming or blocking it, recording history `decided`; this is how a human overrules a
finding the agent left. Such a call SHALL take decisions only: a question answer in it is
refused with `not-blocked` (see `questions`). A comment given with the decisions SHALL
replace the task's comment; without one the previous comment SHALL be kept.

#### Scenario: Overrule left findings
- **WHEN** a task in verification (not blocked) has `F1` and `F2` left and a human runs `factory answer t F1=fix F2=plan`
- **THEN** `F1` becomes `to-fix`, `F2` becomes `plan-gap`, and the task records `decided` with note `F1=fix, F2=plan`

#### Scenario: New comment replaces the old
- **WHEN** the task's comment is `keep the fix small` and a human runs `factory answer t F1=fix and add a test`
- **THEN** the note is `F1=fix; and add a test` and the comment becomes `and add a test`

#### Scenario: An answer with the decisions
- **WHEN** a task in verification (not blocked) has `F1` left and `Q2` open and a human runs `factory answer t F1=fix Q2=b`
- **THEN** it fails with code `not-blocked` and `F1` stays left

### Requirement: Marking findings fixed
The system SHALL let an agent run `factory finding fixed <task> <id>...` (at least one id)
while the task is in `verification`, moving each listed `to-fix`, `to-amend` or `plan-gap`
finding to `fixed`, and SHALL reply with every finding of the task. If any id is not
`to-fix`, `to-amend` or `plan-gap`, unknown or malformed, nothing SHALL be marked.

#### Scenario: Mark a fix and a closed plan gap
- **WHEN** `F1` and `F2` are `to-fix`, `F3` is `plan-gap`, and an agent marks `F1 F3`
- **THEN** `F1` and `F3` become `fixed` and `F2` stays `to-fix`

#### Scenario: Mark an amended plan
- **WHEN** `F1` is `to-amend` and an agent marks `F1`
- **THEN** `F1` becomes `fixed`

#### Scenario: Not to fix
- **WHEN** an agent marks `F1 F2` where `F1` is `to-fix` and `F2` is `needs-decision`
- **THEN** it fails with code `not-to-fix` and a message naming `F2 is needs-decision` and saying only a finding a human decided to fix or amend, or a plan gap the plan now closes, can be marked fixed
- **AND** `F1` stays `to-fix`

### Requirement: Finding storage
The system SHALL keep a task's findings in
`<FACTORY_HOME>/<project>/tasks/<slug>/findings.json` as a pretty-printed JSON array sorted
by id. A task without the file SHALL have no findings. The file SHALL be replaced
atomically (temporary file, then rename).

#### Scenario: Stored shape
- **WHEN** finding `F2` with risk and recommendation is recorded
- **THEN** `findings.json` holds, two-space indented, `[{"id":"F2","severity":"high","category":"correctness","location":"src/todo.rs:42","summary":…,"status":"needs-decision","risk":…,"recommendation":"fix"}]`
- **AND** `risk` and `recommendation` are omitted when absent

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
- **THEN** the last line reads `  decide:  factory answer <slug> F<n>=<fix|leave|plan|amend> …` with one entry per such finding

### Requirement: Markdown verification report
The system SHALL print, with `factory finding list <task> --markdown`, the verification
report for the pull request: `## Verification`, a blank line, the capitalised count with a
final `.`, and when there are findings, a blank line and a table with one row per finding
in list order. The `--markdown` flag SHALL NOT change JSON output.

#### Scenario: Report with findings
- **WHEN** a task has `F1` low/left with summary `a | b` and `F2` high/fixed
- **THEN** the output is `## Verification`, blank, `2 findings, none open.`, blank, `| | Severity | Category | Where | Finding | Status |`, `|---|---|---|---|---|---|`, `| F2 | high | correctness | `src/todo.rs:42` | done flag not persisted on error | fixed |`, then `| F1 | low | correctness | `src/todo.rs:42` | a \| b | left |`

#### Scenario: Escaping in the summary cell
- **WHEN** a summary contains `|` or a newline
- **THEN** `|` is written as `\|` and each newline as a space

#### Scenario: Report without findings
- **WHEN** a task has no findings
- **THEN** the output is `## Verification`, a blank line, and `No findings.`

### Requirement: No plan decision in revise
A human SHALL NOT decide `plan` or `amend` on a finding of a task in `revise` or `review`:
a task with a pull request never goes back to planning and its plan is settled. Such a
decision SHALL fail with code `plan-not-allowed` and nothing SHALL be decided. For `plan`
the message SHALL be `a task in <phase> cannot go back to planning; decide fix or leave,
or record a follow-up`; for `amend` it SHALL say the task cannot amend its plan in that
phase.

#### Scenario: Plan decision refused
- **WHEN** a person answers `F3=plan` on a task blocked in revise
- **THEN** it fails with code `plan-not-allowed` and F3 is unchanged

#### Scenario: Amend decision refused
- **WHEN** a person answers `F3=amend` on a task blocked in revise
- **THEN** it fails with code `plan-not-allowed`, a message saying a task in revise cannot amend its plan, and F3 is unchanged

### Requirement: Amending the plan in verification
A finding decided `amend` SHALL keep the task in verification. The next verification round
SHALL correct the plan to match the code, commit it with a `Decided in verification: …`
line in the design's `## Review`, and mark the finding `fixed`; once nothing else is open
the task SHALL go on to publishing as usual. A `to-amend` finding SHALL never send the task
back to planning.

#### Scenario: Amend, then publish
- **WHEN** `F1` is decided `amend` on a task in verification, and the next round commits the plan correction, marks `F1` fixed and reports `done`
- **THEN** the gate passes and the task moves to publishing
- **AND** the task's history has no `plan-gap` move
