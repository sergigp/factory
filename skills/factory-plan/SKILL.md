---
name: factory-plan
description: Planning phase of a factory task. Turns the task's description into an OpenSpec change in the task's worktree, asking the user questions along the way. Use when a factory task is in `planning`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: planning

**Deliverable:** an OpenSpec change named exactly like the task, in the task's
worktree, that validates. **Gate (checked by the binary):** `openspec validate`.

Planning is interactive. Ask the user whenever something is unclear; several rounds
are expected. A plan that leaves questions open fails later, in building.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `planning`. If `needs_human`
   is not null, the task came back with a plan gap: show the reason, agree the fix with the
   user, then `factory answer <task> "<what was decided>"`.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input: `description`, and `note` if present. `note` is feedback on an
   earlier plan or the plan gap that sent the task back; it must be addressed.
4. If `openspec/changes/<task>/` does not exist, create the change with the OpenSpec
   propose flow (`/opsx:propose`), using the task slug as the change name and the
   description as the brief. If it exists, revise it (`/opsx:update`).
5. Ask the user what you cannot settle from the code. Do not guess requirements.
6. In the proposal, state which evidence publishing must attach (screenshots, command
   output, diagrams), or that none is needed.
7. `openspec validate <task> --type change` until it passes.
8. Commit the change on the task's branch.
9. `factory report <task> done --advance`.

If the gate fails, read the check's detail, fix the change and report again. If you
are blocked on something only the user can decide and they are not answering:
`factory report <task> needs-human --reason "<the question>"`.

The task is now in `ready-for-development`. Summarise the plan for the user in a few
lines. Approving it is their decision.
