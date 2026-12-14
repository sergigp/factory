## ADDED Requirements

### Requirement: Green commit in the verification brief
In `verification`, when the task has a last green gate (see `phase-gates`), the brief SHALL add, after the `Worktree:` line, a line naming its full commit and its phase (for example `Green gate: 3f2a1c0… (building)`), so the audit playbook can skip running the suites when that commit is `HEAD`. Without one, and in every other phase, the brief SHALL be as before. The verification prompt (`prompts/verify.md`) SHALL say what the line means (the suites already passed on that commit) and SHALL tell the agent to run mutation testing and any other long, CPU-heavy command through `factory heavy <task> -- <command>`.

#### Scenario: Verification brief with a green gate
- **WHEN** the instructions of a task in `verification` are asked for, and building's gate passed on commit `3f2a1c0…`
- **THEN** the brief names that full commit and `building` on a line after `Worktree:`

#### Scenario: No green gate
- **WHEN** the instructions of a task in `verification` without a green gate are asked for
- **THEN** the brief is the task and worktree lines only, as before

#### Scenario: Other phases unchanged
- **WHEN** the instructions of a task in `building` with a green gate are asked for
- **THEN** the brief has no green gate line

#### Scenario: Prompt names factory heavy
- **WHEN** the instructions of a task in `verification` are asked for
- **THEN** they tell the agent to run mutation testing through `factory heavy <task> -- <command>`
