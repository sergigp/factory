# Proposal

## Why

Every task stops in `ready-to-build` until a human approves its plan. For tasks the human trusts the factory with end to end, that stop is only a wait: they want to say, when they create the task, "plan it and build it, don't ask me to approve the plan".

## What Changes

- A task gets an **auto build** flag, chosen when it is created (off by default) and kept for its whole life.
- When planning of an auto-build task passes its gate, the task moves through `ready-to-build` straight to `building` in the same advance, with a new history event `auto build`; no human approval is needed and the scheduler goes on with building.
- This holds for every plan of the task, including a plan revised after a plan gap (the human already answered the gap).
- `factory add … --auto-build` and `POST /projects/{p}/tasks` with `auto_build: true` create such a task; every task view carries `auto_build`.
- Desktop: the New task dialog has an "Auto build" checkbox that applies to both "Add to backlog" and "Add and start planning"; the task screen shows "Auto build" beside the task's status, says the build starts by itself while planning, and tells the `auto build` event as a sentence.
- Stored tasks without the field are read as `auto_build: false`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `task-lifecycle`: new requirement "Auto build" (flag on add, the move past ready-to-build, the view field); `History` gains the `auto build` event.
- `cli`: new requirement for `factory add --auto-build`.
- `http-api`: new requirement for `auto_build` in the add body.
- `desktop-board`: new requirement for the "Auto build" checkbox of the New task dialog.
- `desktop-task-screen`: new requirement "Auto build beside the task"; `History sentences` and `When you will be asked` change.

## Complexity

**Level:** medium · one new entity field and transition in the core, threaded through command, HTTP, CLI and the desktop app (real and fake factory).

## Evidence

A terminal session: `factory add "…" --auto-build`, then `factory history` of that task showing `done` into ready-to-build immediately followed by `auto build` into building; a screenshot of the New task dialog with the "Auto build" checkbox and of a task screen showing "Auto build".
