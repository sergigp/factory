# Proposal

## Why

When a task's worktree is gone (removed by hand outside the factory), `work committed` already fails cleanly, but every check that runs a command is started in the missing folder, so `factory gate` and `factory advance` fail as a whole with code `internal` ("could not run `sh` in …"). The gate's other results are lost, `advance` counts no round, and a task left by a run stays stuck with its outcome reported and never acted on, instead of reaching the round cap and a human. Even once the gate fails cleanly, a server run then starts the phase's agent in the missing folder, which fails with `internal` and counts nothing, so the task still never reaches a human.

## What Changes

- Every check that runs a command (declared phase checks and `build`, `test`, `lint`) SHALL fail with detail `the task's worktree is missing`, without being run, when the task's worktree does not exist. This holds in every phase with a gate.
- `factory gate` then returns the gate report (`passed` false, every check listed) instead of an `internal` error; `factory advance` fails the gate, counts a round and blocks past the cap like any failed gate.
- `internal` stays for a check that could not be started for any other reason.
- Before a run starts a phase's agent, a task whose worktree folder does not exist SHALL NOT start one: the task is blocked in its phase with reason `the task's worktree is missing` and history event `worktree missing`, so it waits on a human.

## Capabilities

### New Capabilities

### Modified Capabilities
- `phase-gates`: "Running a check" gains the missing-worktree rule; "Gate error codes" narrows `internal` to other start failures.
- `agent-runs`: "Agent process" gains the missing-worktree rule: no agent starts, the task is blocked for a human.

## Impact

- `crates/factory-core`: the shell check runner, the task runner (now given the worktrees port) and the task entity (a new blocking transition).
- CLI `gate`/`advance`, the server's runs and the board: a missing worktree now shows as failed checks instead of an `internal` error, and a server run blocks the task for a human instead of failing. No HTTP shape, CLI verb or stored-file change.
