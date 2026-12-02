# Proposal

## Why

A task's `failed_checks` shows the latest `gate failed` from anywhere in its history whenever `failed_gates` is above 0. Since a stalled agent also counts a round, a stall in a later phase, or after a human answered, brings back checks that failed in an earlier phase or before the answer: the next agent and the board are told to fix checks that no longer fail.

## What Changes

- `failed_checks` shows the note of the latest `gate failed` entry since the task last entered its phase or a human last answered it, and is null when there is none in that window, even if `failed_gates` is above 0 because of stalls.
- A stall after a gate failure in the same window still shows that gate's checks.
- No change to stored task files, the JSON reply shape, CLI output format or the board.

## Capabilities

### New Capabilities

### Modified Capabilities
- `phase-gates`: "Failed gate counts a round" scopes `failed_checks` to the current round window (since the phase was entered or the last answer).

## Impact

- `crates/factory-core` task model: how `failed_checks` is derived from history.
- Visible through `factory status` (`failed on:`), every task JSON reply (`failed_checks`), the board's "Failed check:" / "The last attempt failed:" lines, and the phase skills that tell agents to act on `failed_checks`.
- No migration: the value is derived from the existing history.
