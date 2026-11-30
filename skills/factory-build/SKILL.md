---
name: factory-build
description: Building phase of a factory task. Follows the project's building playbook to implement the approved plan in the task's worktree, or to rework it after requested changes. Use when a factory task is in `building`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: building

**Deliverable:** the plan implemented, with tests, committed.
**Gate (checked by the binary):** work committed, every task of the plan done, and
the repository's build, test and lint commands pass.

How the plan is implemented is the project's business: it is in the playbook, not
here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `building` and `needs_human`
   is null.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input:
   - `review_request` and `review_round`, if present: a reviewer requested changes,
     and this is that round. Every point must be addressed. They stay in the status
     for the whole round, so later phases see them too.
   - `note`, if it starts with `plan revised after:`: the plan was written again
     after the code was built. This is a second pass, and the playbook says how to
     find what changed.
   - `failed_checks`, if present: the checks that failed the last time the gate was
     tried in this phase.
   - `comment`, if present: what the human wrote when they last resumed the task.
   - `factory question list <task> --json`: what was asked in this phase and the
     answers. `answered` is a decision; `defaulted` means the human left it to you,
     so go with your recommendation.
4. Follow the playbook to implement the plan.
5. Run the build, test and lint commands that `factory config --json` shows, in the
   worktree, and fix what fails. `factory gate <task>` runs the whole gate without
   moving the task.
6. Commit everything on the task's branch. Uncommitted files fail the gate.
7. Report one outcome:
   - Done: `factory report <task> done --advance`.
   - The plan is wrong or incomplete, so that building it would mean inventing
     requirements: `factory report <task> plan-gap --reason "<what is missing>" --advance`.
     Do not work around a plan gap.
   - Blocked or unsure about something a human must decide: ask each question (see
     "Asking a human"), then
     `factory report <task> needs-human --reason "<n> question(s): factory question list <task> --open"`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the `note`,
the `comment`, the `review_request` with its `review_round`, and `failed_checks`.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded with `factory question add`.
- **Commit, do not push, and do not open a pull request.** Publishing does both.
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- **Stay inside the phase.** Never rewrite the plan to fit the code. A plan that is
  wrong is a plan gap. The one exception is a reviewer's request: a reviewer has
  the plan's authority, so after requested changes you amend the plan for exactly
  the points requested, as the playbook says, and nothing beyond them.
- **Do not weaken the checks**: no disabled tests, relaxed lint rules or edited
  config to get through the gate.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## Asking a human

One command per question:

```bash
factory question add <task> --question "<the question>" \
  --context "<why it matters, which decision it unlocks>" \
  --option "<an answer>" --option "<another>" \
  --recommendation <the letter of the option you would choose>
```

Options are lettered a, b, c in the order given. An open-ended question has no
`--option`, and its `--recommendation` is your own answer in words. Every question
has a recommendation: a human may leave a question to you, and then you go with
it.

## If the gate fails

`advance` prints each check. Fix the failing ones, commit, and report `done` again.
The binary allows two more rounds; after that it raises needs human on its own.

Finish with what `factory status <task>` says now.
