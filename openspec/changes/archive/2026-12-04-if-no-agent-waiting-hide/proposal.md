# Proposal

## Why

With nothing waiting on the human, the board still shows a "Waiting on you · 0" strip saying "Nothing here needs you.": a band of noise above the columns that takes space and draws the eye for no reason.

## What Changes

- The "Waiting on you" strip is not shown when no task of the current project waits on the human and no other project has a waiting task.
- When nothing waits in the current project but other projects do, the strip shows only the "<n> waiting in <project>" pills: no "Waiting on you · 0" heading and no "Nothing here needs you.".
- With at least one waiting task in the current project, the strip is unchanged.

## Capabilities

### New Capabilities

### Modified Capabilities
- `desktop-board`: the "Waiting on you strip" requirement no longer shows an empty strip.

## Impact

- `apps/desktop/src/board/WaitingStrip.tsx` and its test.
- `e2e-tests/tests/happy-path.spec.js`: the step that asserted "Nothing here needs you." asserts the strip is gone.
- No HTTP API, CLI or stored-file change.

## Evidence

Two screenshots of the board in a browser: a project with nothing waiting anywhere (no strip above the columns), and a project with nothing waiting while another project has a waiting task (only the "<n> waiting in <project>" pill).
