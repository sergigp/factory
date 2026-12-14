## MODIFIED Requirements

### Requirement: Phase instructions
The `instructions` query SHALL return a brief naming the task and its worktree, a blank
line, then, in `revise`, the round's reasons and comments (see `pull-request-review`),
then the factory's built-in prompt for the task's current phase (`prompts/plan.md`,
`build.md`, `verify.md`, `publish.md` or `revise.md`). It SHALL NOT depend on whether the task is blocked and SHALL NOT include the
playbook's text. The text form SHALL end in exactly one newline.

#### Scenario: Brief
- **WHEN** the instructions of `add-due-dates` in `building` with worktree `/worktrees/add-due-dates` are asked for
- **THEN** the first line is "You do the building phase of the factory task `add-due-dates`. Nobody is present: never ask anything in the conversation and never stop to wait for an answer. Follow the instructions below exactly, and end by reporting the outcome to the factory."
- **AND** lines 3 to 6 are "Task: add-due-dates", "Worktree: /worktrees/add-due-dates", "" and "# Factory: building"

#### Scenario: Task without a worktree
- **WHEN** the task has no worktree
- **THEN** the brief says "Worktree: (none)"

#### Scenario: Revise skill
- **WHEN** the instructions of a task in `revise` are asked for
- **THEN** they hold the round's reasons and comments, then "# Factory: revise", the skill that tells the agent to answer each comment with `factory comment … --reply`, never to merge, approve or dismiss a review, and to end with `factory report <task> done --complexity …` or `needs-human`

#### Scenario: Verification applies an amend
- **WHEN** the instructions of a task in `verification` are asked for
- **THEN** "# Factory: verification" tells the agent that a `to-amend` finding is applied by editing the plan to match the code, committing it with a `Decided in verification: …` line in the design's `## Review`, then `factory finding fixed <task> <id>`
- **AND** it allows editing the plan only for a decided amend or a correction the playbook asks for, and still makes a plan wrong in what the program should do a `plan-gap` finding
- **AND** it lists `amend` among the decisions and recommendations

#### Scenario: Building may correct the plan as the playbook says
- **WHEN** the instructions of a task in `building` are asked for
- **THEN** "# Factory: building" allows the plan corrections the playbook asks for, recorded as `Decided while building` lines, and still forbids working around a plan gap in behaviour
