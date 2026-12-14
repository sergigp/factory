## Why

Every gate runs the full build, test and lint (1-2 min with e2e), even on a commit the task's last gate already passed on, and verification's playbook runs the same suite again at its step 0. Heavy work of different tasks and projects also runs at once on one machine: a chessbook gate timed out while cargo-mutants ran for a yarrtube verification.

## What Changes

- A gate skips `build`, `test` and `lint` when the task's worktree is clean at exactly the commit of the task's last green gate; each skipped command shows as passing, its detail saying it was skipped and on which earlier gate. Every other check always runs. Any new commit runs the full gate.
- The factory records the commit of each green gate that covered the commands (`advance` and `factory gate` alike), in a new file next to the task record.
- `factory status --json` shows that record as `green_gate`; the verification agent's brief names its commit, so the audit playbook can skip its own step 0 run (sergigp/factory-playbooks#6).
- A machine-wide pool of heavy-work slots (`[server] heavy_slots` in `server.toml`, default 1) is shared by every project: a gate holds a slot while it runs its commands, and so does `factory heavy <task> -- <command>`, a new wrapper agents run mutation testing through. A task waiting for a slot shows `queued_for_slot` in its status.
- The verification prompt tells the agent to run mutation testing and other long, CPU-heavy commands through `factory heavy`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `phase-gates`: commands skipped on an already-green commit; green gates recorded; gates take a heavy-work slot.
- `server-runtime`: `heavy_slots` in `server.toml`.
- `cli`: `factory heavy`; `green_gate` and `queued_for_slot` in the status.
- `agent-runs`: the verification brief names the last green gate's commit and the prompt names `factory heavy`.

## Complexity

**Level:** medium · gate logic, a cross-process lock pool and a new CLI command, all small but touching gate, status and wiring.

## Evidence

A terminal session with a temporary `FACTORY_HOME`: `factory gate` on a task twice at the same commit, the second showing `build`, `test`, `lint` skipped; then two `factory heavy` runs started together, the second's `factory status --json` showing `"queued_for_slot": true` until the first ends.
