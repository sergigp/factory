## ADDED Requirements

### Requirement: Green gate record
When a gate that includes `build`, `test` or `lint` passes whole, whether checked by `factory advance` or by `factory gate`, and the task's worktree was clean when the gate read it, the factory SHALL record the commit the worktree was at, the phase and the time as the task's last green gate, replacing the earlier one. A failing gate, a gate without those commands, a gate that skipped them and a gate on a worktree with uncommitted files SHALL leave the record as it was. The record SHALL be stored in a new file next to the task's record; a task without that file (every task stored before this change) SHALL have no green gate.

#### Scenario: Advance records the green commit
- **WHEN** a task in `building` reported `done`, its worktree is clean at commit `3f2a1c0…`, and its gate passes
- **THEN** the task's last green gate is that commit, phase `building`, at the time of the gate

#### Scenario: A failing gate records nothing
- **WHEN** a task whose last green gate is commit A is gated at commit B and `test` fails
- **THEN** its last green gate is still commit A

#### Scenario: Planning records nothing
- **WHEN** a task in `planning` passes its gate
- **THEN** it has no green gate recorded

#### Scenario: Task stored before the change
- **WHEN** a task has no green gate file
- **THEN** it has no green gate, and its next gate runs every command

### Requirement: Commands skipped on a green commit
A gate SHALL NOT run `build`, `test` and `lint` when the task's worktree is clean and at exactly the commit of the task's last green gate; each of them SHALL then pass with a detail saying it was skipped and why, naming the commit and the phase of the gate it passed in (for example `skipped: 3f2a1c0 passed the building gate`). Any other commit, or uncommitted files, SHALL run them as before. Every other check of the gate (`questions answered`, `work committed`, `findings settled`, `work pushed`, `comments answered`, declared phase checks) SHALL always run. The gate written to the task's factory log SHALL carry these details, so the log says which commands were skipped and why.

#### Scenario: A verification round that commits nothing
- **WHEN** building's gate passed on commit `3f2a1c0…`, and verification reports `done` with no new commit, no open finding, and the worktree clean
- **THEN** `factory advance` moves the task to `publishing` without running build, test or lint
- **AND** the gate in the task's log shows `build`, `test` and `lint` passing with a detail naming `3f2a1c0` and the building gate

#### Scenario: A new commit runs the full gate
- **WHEN** the task's last green gate is commit A and the worktree is clean at commit B
- **THEN** build, test and lint run

#### Scenario: Uncommitted files run the full gate
- **WHEN** the worktree is at the green commit with 1 uncommitted file
- **THEN** build, test and lint run, and `work committed` fails

#### Scenario: Other checks still run
- **WHEN** a task in `verification` is at its green commit and finding F2 needs a decision
- **THEN** build, test and lint are skipped and the gate fails on `findings settled`

#### Scenario: Declared checks still run
- **WHEN** a task in `building` at its green commit declares the building check `all tasks ticked`
- **THEN** `all tasks ticked` runs, and build, test and lint are skipped

### Requirement: Heavy-work slot for gates
A gate SHALL hold one slot of the machine's heavy-work pool (see `server-runtime` and `cli`'s `factory heavy`) while it runs `build`, `test` and `lint`, waiting while every slot is held by another gate or `factory heavy` run, of any task of any project on the machine. While it waits, the task's status SHALL show `queued_for_slot` true. A gate whose commands are all skipped, or that has none, SHALL take no slot. The other checks SHALL run without a slot. A slot SHALL be freed when the gate's commands end, however the process holding it ends.

#### Scenario: Two gates at once
- **WHEN** the pool has 1 slot, the gate of task A is running its commands, and task B reaches its gate
- **THEN** B's commands do not start until A's end
- **AND** while B waits, `factory status B --json` shows `queued_for_slot` true, and false once B has the slot

#### Scenario: Skipped gate does not wait
- **WHEN** every slot is held and task B's gate skips its commands
- **THEN** B's gate completes without waiting

#### Scenario: Several slots
- **WHEN** the pool has 2 slots and two gates are running their commands
- **THEN** a third gate waits until one of them ends
