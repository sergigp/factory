---
name: factory-publish
description: Publishing phase of a factory task. Follows the project's publishing playbook to push the verified branch and open the pull request with its description, verification report and evidence. Use when a factory task is in `publishing`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: publishing

**Deliverable:** branch pushed; pull request open with title, description,
verification report and evidence. **Gate (checked by the binary):** the task's branch
has an open pull request.

How the pull request is prepared is the project's business: it is in the playbook,
not here.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `publishing` and
   `blocked` is null.
2. Work in the `worktree` path from the status.
3. Gather what the playbook needs from the factory:
   - the verification report: `factory finding list <task> --markdown`. It goes in
     the pull request as printed;
   - `gh pr view <task>`: if an earlier try of this phase already opened the pull
     request, update it; never open a second one;
   - `factory question list <task> --json`: what was asked in this phase and the
     answers, if the task resumed after one.
4. Follow the playbook to push the branch and to create or update the pull request.
5. `factory gate <task>` until it passes: it runs the gate without moving the task.
6. Report one outcome, then stop. It is the last thing you do:
   - Pull request open and complete: `factory report <task> done`.
   - Something only a human can resolve (evidence that cannot be produced, no remote
     or no permission, a conflict with the base branch, CI that stays red): ask it
     with `factory question add <task> --question "<what failed and what you tried>" [--option "…" --option "…"] --recommendation <letter, or your own words>`,
     then `factory report <task> needs-human --reason "<what failed>"`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the `note`,
the `comment`, and `failed_checks`. Read with them `attachments`, if any: images
the human attached; open each `path` and look at it with the description.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded with `factory question add`.
- **Push only the task's branch.** Never force-push without `--force-with-lease`, never push to the base branch, never merge.
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- **Stay inside the phase.** Do not change the code or the plan, beyond a mechanical fix the playbook allows.
- **Do not weaken the checks**: no disabled tests, relaxed lint rules or edited
  config to get through the gate.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## If the gate fails

`factory gate <task>` prints each check: fix what failed and run it again before you
report. Running it moves nothing and counts no round.

The factory checks the gate itself once you have reported and stopped. If it fails
there, the task stays in this phase and a fresh agent starts with `failed_checks` in
the status. The binary allows one failed round, then blocks the task for a human.

End with the pull request link and the outcome you reported. Do not run
`factory advance`: whoever started you does that. Once the gate passes the task is
`published`, and the factory's part ends: a human reviews and merges the pull
request, then runs `factory close <task>`.
