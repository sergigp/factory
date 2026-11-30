---
name: factory-build
description: Building phase of a factory task. Implements the approved OpenSpec change in the task's worktree, or reworks it after requested changes. Use when a factory task is in `building`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: building

**Deliverable:** code and tests committed; every task in the change ticked.
**Gate (checked by the binary):** work committed, all tasks ticked, and the
repository's build, test and lint commands pass.

You work without a human present. Do not ask questions in the conversation: decide,
or raise needs human.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `building` and `needs_human`
   is null.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input:
   - `openspec/changes/<task>/` (proposal, design, specs, tasks).
   - `note`, if present: after requested changes it holds what the reviewer asked for.
     Address every point. Add a task to `tasks.md` for each one and tick it when done.
   - `factory history <task>` if `failed_gates` is above 0, to see which checks failed
     in earlier rounds.
4. Implement the change with `/opsx:apply <task>`. Tick each task in `tasks.md` as it
   is done. Follow the repository's conventions (its `CLAUDE.md`, its architect skill).
5. Run the build, test and lint commands that `factory config --json` shows, in the
   worktree, and fix what fails. `factory gate <task>` runs the whole gate without
   moving the task.
6. Commit everything on the task's branch. Uncommitted files fail the gate.
7. Report one outcome:
   - Done: `factory report <task> done --advance`.
   - The plan is wrong or incomplete, so that building it would mean inventing
     requirements: `factory report <task> plan-gap --reason "<what is missing>" --advance`.
     Do not work around a plan gap.
   - Blocked or unsure about something a human must decide: write the questions to
     `<task_dir>/questions.md` (`task_dir` is in the status), then
     `factory report <task> needs-human --reason "<one-line summary>"`.

## If the gate fails

`advance` prints each check. Fix the failing ones, commit, and report `done` again.
The binary allows two more rounds; after that it raises needs human on its own. Do
not weaken tests, lint rules or the config to get through.

Finish with what `factory status <task>` says now.
