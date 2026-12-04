---
name: factory-build
description: Building phase of a factory task. Follows the project's building playbook to implement the approved plan in the task's worktree. Use when a factory task is in `building`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: building

**Deliverable:** the plan implemented, with tests, committed.
**Gate (checked by the binary):** work committed, no question left open, the building
checks the project declares (every task of the plan done, for example), and the
repository's build, test and lint commands pass.

How the plan is implemented is the project's business: it is in the playbook, not
here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `building` and `blocked`
   is null.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input:
   - `note`, if it starts with `plan revised after:`: the plan was written again
     after the code was built. This is a second pass, and the playbook says how to
     find what changed.
   - `failed_checks`, if present: the checks that failed the last time the gate was
     tried in this phase.
   - `comment`, if present: what the human wrote when they last resumed the task.
   - `attachments`, if any: images the human attached; open each `path` and look at
     it with the description.
   - `factory question list <task> --json`: what was asked in this phase and the
     answers. `answered` is a decision; `defaulted` means the human left it to you,
     so go with your recommendation.
4. Follow the playbook to implement the plan.
5. Run the build, test and lint commands that `factory config --json` shows, in the
   worktree, and fix what fails.
6. Commit everything on the task's branch. Uncommitted files fail the gate.
7. `factory gate <task>` until it passes: it runs the whole gate without moving the
   task.
8. Report one outcome, then stop. It is the last thing you do:
   - Done: `factory report <task> done`.
   - The plan is wrong or incomplete, so that building it would mean inventing
     requirements: `factory report <task> plan-gap --reason "<what is missing>"`.
     Do not work around a plan gap.
   - Blocked or unsure about something a human must decide: ask each question (see
     "Asking a human"), then
     `factory report <task> needs-human --reason "<n> question(s): factory question list <task> --open"`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the `note`,
the `comment`, and `failed_checks`.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded with `factory question add`.
- **Commit, do not push, and do not open a pull request.** Publishing does both.
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- **Stay inside the phase.** Never rewrite the plan to fit the code. A plan that is
  wrong is a plan gap.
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
has a recommendation: a human can accept it in one move.

## If the gate fails

`factory gate <task>` prints each check: fix the failing ones, commit, and run it
again before you report. Running it moves nothing and counts no round.

The factory checks the gate itself once you have reported and stopped. If it fails
there, the task stays in this phase and a fresh agent starts with `failed_checks` in
the status. The binary allows two failed rounds, then blocks the task for a human.

End with the outcome you reported. Do not run `factory advance`: whoever started you
does that.
