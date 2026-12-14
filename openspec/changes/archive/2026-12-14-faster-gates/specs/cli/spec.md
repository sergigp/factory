## ADDED Requirements

### Requirement: Heavy command
`factory heavy <task> -- <program> [args…]` SHALL run the program with its arguments, in the current directory, with the terminal's input and output, while holding one slot of the machine's heavy-work pool (see `phase-gates` and `server-runtime`), waiting first while every slot is held. While it waits it SHALL print a line to stderr saying it waits for a heavy-work slot, and the task's status SHALL show `queued_for_slot` true. It SHALL exit with the program's exit status, and free the slot when the program ends. It SHALL run on the machine it is called on, never through a factory server, and fail with code `not-found` when no task has that slug, without running the program. It SHALL NOT cap how long the program runs.

#### Scenario: Runs the command
- **WHEN** an agent runs `factory heavy add-due-dates -- cargo mutants --in-diff diff.patch` and no slot is held
- **THEN** `cargo mutants` runs at once in the agent's directory and `factory heavy` exits with its status

#### Scenario: Waits for a slot
- **WHEN** the pool has 1 slot and another task's gate is running its commands
- **THEN** the program starts only once that gate's commands end, and meanwhile `factory status add-due-dates --json` shows `queued_for_slot` true

#### Scenario: Failing program
- **WHEN** the program exits with status 3
- **THEN** `factory heavy` exits with status 3 and the slot is free

#### Scenario: Unknown task
- **WHEN** no task is called `nope`
- **THEN** `factory heavy nope -- true` fails with code `not-found` and runs nothing

### Requirement: Green gate and slot wait in the status
The task view (`factory status --json`, and the HTTP API's task) SHALL include `green_gate`: `{ "commit", "phase", "at" }` of the task's last green gate (see `phase-gates`), or null when it has none; and `queued_for_slot`: true while a gate or `factory heavy` of the task waits for a heavy-work slot, else false. The short status SHALL say, on its phase line or a line of its own, that the task waits for a heavy-work slot while `queued_for_slot` is true.

#### Scenario: Green gate in the status
- **WHEN** building's gate passed on commit `3f2a1c0…`
- **THEN** `factory status --json` has `green_gate` with that full commit, `building` and the gate's time

#### Scenario: No green gate
- **WHEN** the task never passed a gate with commands
- **THEN** `green_gate` is null

#### Scenario: Queued in the short status
- **WHEN** the task's gate waits for a slot
- **THEN** `factory status <task>` says it waits for a heavy-work slot
