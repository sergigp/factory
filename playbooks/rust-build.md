---
name: rust-build
phase: building
description: Implements an approved OpenSpec change in a Rust project, task by task, following the project's apply guidance and the rust-architect conventions.
---

# rust-build

Adapted from the OpenSpec apply workflow (`/opsx:apply`) for a run with nobody
present.

## Applies to

- Rust projects built with cargo.
- Plans written by the `openspec-plan` playbook: an OpenSpec change named after the
  task, in `openspec/changes/<task>/` in the worktree.

## Inputs

Beyond what every playbook receives:

- `openspec instructions apply --change "<task>" --json`: the context files to read,
  the task list with each task's source path and line, and the project's own apply
  guidance (from `openspec/config.yaml`). That guidance is part of this playbook:
  follow it, except where it tells you to ask, pause, push or open a pull request.
- The `rust-architect` skill, for the conventions. If it is not available, use the
  repository's `CLAUDE.md` and the conventions the surrounding code follows.

## Steps

1. **Get the apply instructions** and read every context file they list (proposal,
   specs, design, tasks). If the instructions report the change as blocked or an
   artifact as missing, that is a plan gap: end with it.

2. **After requested changes** (the note holds what a reviewer asked for): before
   anything else, add one unticked task to `tasks.md` for each point of the request,
   in a new section at the end named `Review round <n>`. The apply instructions do
   nothing when every task is ticked, so the tasks must exist first. Then get the
   apply instructions again.

3. **After a failed gate** (failed rounds above 0): read which checks failed in the
   task's history and fix those first.

4. **Implement the pending tasks in order.** For each:
   - Confirm the checkbox at the task's source path and line still matches its
     description; if not, get the apply instructions again.
   - Make the change, minimal and scoped to the task, following the conventions and
     the project's apply guidance (for example, one red-green-refactor cycle per TDD
     task).
   - Tick it: `- [ ]` to `- [x]`. Only when its behaviour is fully implemented, never
     when it is partial or deferred.
   - Commit, with the repository's commit convention (`git log --oneline -20` shows
     it). The ticked `tasks.md` is part of the commit.

5. **Tasks an agent cannot do.** A manual check the task list reserves for a human
   (a native control, a real device, visual judgement) stays unticked only if the
   plan's format allows the gate to pass with it; otherwise it is a question for a
   human. Never tick a check you did not perform exactly as written, and never
   replace it with an equivalent action.

6. **Run the checks** the factory's gate will run (`factory config --json` shows the
   build, test and lint commands) plus `cargo fmt --check`, in the worktree. Fix what
   fails. `factory gate <task>` runs the gate without moving the task.

7. **Leave nothing uncommitted.** Do not push and do not open a pull request:
   publishing does both.

## Results

The work is complete when every task is ticked, the checks pass and everything is
committed.

## When to stop for a human

Where the apply workflow says "pause" or "ask", do this instead:

- **A task is unclear, or two readings are both reasonable**: a question for a human,
  with the readings as options and your recommendation.
- **A task needs work beyond what the specs and tasks describe**, or you are tempted
  to drop, narrow, defer or accept an exception to specified behaviour to get
  through: a plan gap. Never narrow it silently and never work around it.
- **The design's types, signatures or call stack turn out to be wrong** while
  building: a plan gap.
- **An error or blocker you cannot resolve** (a missing credential, a service you
  cannot reach): a question for a human, saying what you tried.

Documentation outside the task list (the README, for example) is in scope only when
a task or the proposal says so.
