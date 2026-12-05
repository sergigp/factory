---
name: factory-plan
description: Planning phase of a factory task. Follows the project's planning playbook to turn the task's description into a plan in the task's worktree, in rounds - each round ends with a batch of questions for a human or with the plan. Use when a factory task is in `planning`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: planning

**Deliverable:** a plan in the task's worktree, committed, complete enough to be built
without further questions. **Gate (checked by the binary):** no question left open, and the planning checks the
project declares (whether the plan validates, for example).

Planning works in rounds, with nobody present. A round ends with questions for a human
or with the plan. Several rounds are expected: a plan that leaves questions open fails
later, in building. What a plan looks like, how it is written and when to ask is the
project's business: it is in the playbook, not here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `planning` and `blocked`
   is null. A blocked task waits for a human's answer; it is not yours to move.
2. Work in the `worktree` path from the status, never in the main checkout.
3. Read the input:
   - `description`, and `note` if present. `note` is feedback on an earlier plan or
     the plan gap that sent the task back; it must be addressed. After a plan gap the
     task arrives blocked: by the time you run, they have answered, and their
     answer is the `comment`.
   - `factory question list <task> --json`: every question asked so far. `answered`
     is a decision. `defaulted` (only in tasks answered by an earlier factory) means
     the human left it to you: go with your recommendation and record it as an
     assumption.
   - `comment` in the status: what the human wrote beyond their answers when they
     last resumed the task, if anything.
   - `attachments`, if any: images the human attached; open each `path` and look at
     it with the description.
   - `<task_dir>/exploration.md`, if it exists: the notes of the earlier rounds.
4. Follow the playbook for one round. It ends in one of two ways.

### The round ends with questions

5. Write the round's notes to `<task_dir>/exploration.md` (`task_dir` is in the
   status), replacing what was there. The human reads them next to the questions.
6. Ask each question, one command each:

   ```bash
   factory question add <task> --question "<the question>" \
     --context "<why it matters, which decision it unlocks>" \
     --option "<an answer>" --option "<another>" \
     --recommendation <the letter of the option you would choose>
   ```

   Options are lettered a, b, c in the order given. An open-ended question has no
   `--option`, and its `--recommendation` is your own answer in words. Every question
   has a recommendation: a human can accept it in one move.
7. `factory report <task> needs-human --reason "<n> question(s): factory question list <task> --open"`,
   then stop. The task is blocked. When a human answers, planning runs again from
   step 1.

### The round ends with the plan

5. `factory gate <task>` until it passes: it runs the same check the binary will.
6. Commit the plan on the task's branch. Update `<task_dir>/exploration.md` with
   what was decided.
7. `factory report <task> done`, then stop. It is the last thing you do.

The factory checks the gate once you have stopped and moves the task to
`ready-to-build`. End with a summary of the plan in a few lines. Approving it is a
human's decision, and so is running `factory advance`: do neither.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it.
You give it: the task slug, the `worktree`, the `task_dir`, the base branch
(`factory config --json`), the `description`, the `note`, the questions with their
answers, the `comment`, and the earlier notes.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded
  with `factory question add`, and the round ends.
- **Planning artifacts only.** Never edit the project's code, and do not start
  implementing once the plan is written.
- **Commit, do not push.**
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## If the gate fails

`factory gate <task>` prints each check: read its detail, fix the plan and run it
again before you report. If the gate fails after you reported, the task stays in
planning and a fresh agent starts with `failed_checks` in the status.
