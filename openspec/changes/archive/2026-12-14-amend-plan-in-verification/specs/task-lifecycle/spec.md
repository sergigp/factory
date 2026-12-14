## MODIFIED Requirements

### Requirement: Next steps
Every task view SHALL carry `next_steps`, the full commands legal for the task now, for whoever makes the next move. A task waiting on its agent SHALL list one `factory report <slug> <outcome>` per outcome its phase accepts, in the order `done`, `plan-gap`, `needs-human`, with ` --reason "<why>"` for the last two and, in `publishing` and `revise`, ` --complexity <low|medium|high> --complexity-reason "<why>"` for `done`, or `factory advance <slug>` once an outcome is reported. A task in `revise` with nothing reported SHALL also list `factory comment <slug> <comment-id> <done|question|follow-up|finding> --note "<one line>"` first. A task in `review`, not blocked, SHALL list `factory approve <slug>` when its route is `human`, then `factory route <slug> human` when its route is `auto` or `factory route <slug> auto` when it is `human`. A task in `merging`, not blocked, SHALL list none.

#### Scenario: Next steps per situation
- **WHEN** tasks are in `backlog`, `planning`, `ready-to-build`, `building` with `done` reported, blocked in `verification`, `review` with route `auto`, `review` with route `human`, `closed`, `cancelled`
- **THEN** their next steps are `factory plan add-due-dates`; `factory report add-due-dates done` and `factory report add-due-dates needs-human --reason "<why>"`; `factory build add-due-dates` and `factory feedback add-due-dates "<text>"`; `factory advance add-due-dates`; `factory answer add-due-dates`; `factory route add-due-dates human`; `factory approve add-due-dates` and `factory route add-due-dates auto`; none; none

#### Scenario: Building and verification list every outcome
- **WHEN** a task is in `building` or `verification` with nothing reported
- **THEN** its next steps are `factory report <slug> done`, `factory report <slug> plan-gap --reason "<why>"` and `factory report <slug> needs-human --reason "<why>"`

#### Scenario: Revise
- **WHEN** a task is in `revise` with nothing reported
- **THEN** its next steps are `factory comment <slug> <comment-id> <done|question|follow-up|finding> --note "<one line>"`, `factory report <slug> done --complexity <low|medium|high> --complexity-reason "<why>"` and `factory report <slug> needs-human --reason "<why>"`

#### Scenario: Findings await a decision
- **WHEN** a task is blocked in `verification` and findings F2 and F3 need a decision
- **THEN** `factory status` shows the single next step `factory answer add-due-dates F2=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>`
