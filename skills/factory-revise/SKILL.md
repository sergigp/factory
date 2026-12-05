---
name: factory-revise
description: Revise phase of a factory task. Follows the project's revise playbook to answer the comments, conflicts or red CI of the task's pull request in one round. Use when a factory task is in `revise`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: revise

**Deliverable:** one revise round of the task's pull request: every comment of the
round has an outcome, the conflicts are resolved and CI is fixed, as the round's
reasons say, and the work is pushed to the pull request. **Gate (checked by the
binary):** no question left open, the work pushed (the pull request's head is the
worktree's), every comment of the round answered, the findings settled, the revise
checks the project declares, and the repository's build, test and lint commands pass.

How each reason is handled is the project's business: it is in the playbook, not
here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `revise` and `blocked` is
   null.
2. Work in the `worktree` path from the status, on the task's branch.
3. Read the input:
   - the round above these instructions: `Revise round <n>: <reasons>`, then each
     comment of the round with its id, its author (a person or a bot), its file and
     line when inline, and its text. `factory comments <task> --json` lists every
     comment of the pull request with the outcomes recorded so far;
   - `failed_checks`, if present: the checks that failed the last time the gate was
     tried in this phase;
   - `comment`, if present: what the human wrote when they last resumed the task;
   - `factory question list <task> --json`: what was asked in this phase and the
     answers. `answered` is a decision; `defaulted` means the human left it to you.
4. Follow the playbook to handle the round's reasons: `rebase` (the branch conflicts
   with its base branch: rebase it and resolve the conflicts), `ci` (a check of the
   pull request's head failed: fix it), `comments` (each comment of the round).
5. Give every comment of the round one outcome, once its work is pushed:

   | Outcome | When | Command |
   |---|---|---|
   | `done` | You did what the comment asks, or answered its question. | `factory comment <task> <id> done --note "<what you did>" --reply "<reply>"` |
   | `question` | Only a person can decide it. | `factory question add …`, then `factory comment <task> <id> question --question <Q-id> --note "<what is asked>"` |
   | `follow-up` | It is worth doing, but not in this pull request. | `factory comment <task> <id> follow-up --note "<the follow-up task, in one line>" --reply "<reply>"`: the factory creates a backlog task from the note |
   | `finding` | It points at a problem you record rather than fix here. | `factory finding add …`, then `factory comment <task> <id> finding --finding <F-id> --note "<why>" --reply "<reply>"` |

   `--reply` posts the text in the comment's thread on the pull request as the
   factory's reply: never reply with `gh` yourself, or the factory takes your reply
   for a new comment to answer. A comment from a bot gets an outcome too.
6. Push the branch: `git push --force-with-lease origin <task>` after a rebase,
   `git push` otherwise.
7. `factory gate <task>` until it passes: it runs the whole gate without moving the
   task.
8. Report one outcome, then stop. It is the last thing you do:
   - Done:
     `factory report <task> done --complexity <low|medium|high> --complexity-reason "<why>" [--deploy-steps] [--manual-rollback]`,
     the complexity of the whole pull request as it is now. `--deploy-steps` when
     deploying it needs steps beyond the usual, `--manual-rollback` when undoing it
     needs more than a revert. The factory keeps the highest complexity ever
     reported, so a lower one changes nothing.
   - Blocked or unsure about something a human must decide: ask each question with
     `factory question add <task> --question "…" [--option "…" --option "…"] --recommendation <letter, or your own words>`,
     then `factory report <task> needs-human --reason "<n> question(s): factory question list <task> --open"`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the round's
reasons and comments, the `comment`, and `failed_checks`.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded
  with `factory question add`.
- **Push only the task's branch.** Never force-push without `--force-with-lease`,
  never push to the base branch.
- **Never merge, approve or dismiss.** Do not merge the pull request, approve it,
  post `/approve`, dismiss a review or resolve a thread: the factory merges, and only
  a person approves.
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- **Stay inside the round.** Do what the round's reasons need, no more. A comment
  that asks for more than this pull request should do is a `follow-up`, not a
  change of scope. A task with a pull request never goes back to planning.
- **Do not weaken the checks**: no disabled tests, relaxed lint rules or edited
  config to get through the gate.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## If the gate fails

`factory gate <task>` prints each check: fix the failing ones, push, and run it
again before you report. Running it moves nothing and counts no round.

The factory checks the gate itself once you have reported and stopped. If it fails
there, the task stays in this phase and a fresh agent starts with `failed_checks` in
the status. The binary allows two failed rounds, then blocks the task for a human.

End with the outcome you reported. Do not run `factory advance`: whoever started you
does that. Once the gate passes the task is back in `review`, where the factory
watches the pull request again.
