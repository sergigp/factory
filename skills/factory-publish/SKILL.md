---
name: factory-publish
description: Publishing phase of a factory task. Follows the project's publishing playbook to push the verified branch and open or update the pull request with its description, verification report and evidence. Use when a factory task is in `publishing`, or when factory-next sends you here.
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
   `needs_human` is null.
2. Work in the `worktree` path from the status.
3. Gather what the playbook needs from the factory:
   - the verification report: `factory finding list <task> --markdown`. It goes in
     the pull request as printed;
   - `pull_request_url` in the status: if set, the task is back after requested
     changes and the pull request exists. Update it; never open a second one;
   - `review_request` and `review_round`: after requested changes, what the reviewer
     asked for. It stays in the status until the task is back in review;
   - `factory question list <task> --json`: what was asked in this phase and the
     answers, if the task resumed after one.
4. Follow the playbook to push the branch and to create or update the pull request.
5. Report one outcome:
   - Pull request open and complete: `factory report <task> done --advance`.
   - Something only a human can resolve (evidence that cannot be produced, no remote
     or no permission, a conflict with the base branch, CI that stays red): ask it
     with `factory question add <task> --question "<what failed and what you tried>" [--option "…" --option "…"] --recommendation <letter, or your own words>`,
     then `factory report <task> needs-human --reason "<what failed>"`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the `note`,
the `comment`, the `review_request` with its `review_round`, and `failed_checks`.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a question recorded with `factory question add`.
- **Push only the task's branch.** Never force-push without `--force-with-lease`, never push to the base branch, never merge.
- **Do not move the task from inside the playbook.** Only the steps of this skill
  run `factory report`.
- **Stay inside the phase.** Do not change the code or the plan, beyond a mechanical fix the playbook allows. Anything that closes or archives the plan belongs to the review phase, after approval.
- **Do not weaken the checks**: no disabled tests, relaxed lint rules or edited
  config to get through the gate.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## If the gate fails

`advance` prints each check. Fix what failed and report `done` again. The binary
allows one retry, then raises needs human itself.

Once the task is in `ready-to-review`, end with the pull request link.
