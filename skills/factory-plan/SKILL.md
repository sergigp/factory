---
name: factory-plan
description: Planning phase of a factory task. Follows the project's planning playbook to turn the task's description into a plan in the task's worktree, asking the user questions along the way. Use when a factory task is in `planning`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: planning

**Deliverable:** a plan in the task's worktree, committed, complete enough to be built
without further questions. **Gate (checked by the binary):** the plan validates.

Planning is interactive. Ask the user whenever something is unclear; several rounds
are expected. A plan that leaves questions open fails later, in building. What a plan
looks like and how it is written is the project's business: it is in the playbook,
not here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `planning`. If `needs_human`
   is not null, the task came back with a plan gap: show the reason, agree the fix
   with the user, then `factory answer <task> "<what was decided>"`.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input: `description`, and `note` if present. `note` is feedback on an
   earlier plan or the plan gap that sent the task back; it must be addressed.
4. Follow the playbook to write the plan, or to revise the one that exists.
5. `factory gate <task>` until it passes: it runs the same check the binary will.
6. Commit the plan on the task's branch.
7. `factory report <task> done --advance`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it.
You give it: the task slug, the `worktree`, the `task_dir`, the base branch
(`factory config --json`), the `description` and the `note`.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Ask here, in the conversation.** Planning is the one phase where the user is
  present. Ask what changes the plan; do not guess requirements, and do not ask what
  the code already answers.
- **Planning artifacts only.** Never edit the project's code, and do not start
  implementing once the plan is written.
- **Commit, do not push.**
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
tell the user what it says and stop. There is no fallback.

## If the gate fails

Read the check's detail, fix the plan and report again. If you are blocked on
something only the user can decide and they are not answering:
`factory report <task> needs-human --reason "<the question>"`.

The task is now in `ready-for-development`. Summarise the plan for the user in a few
lines. Approving it is their decision.
