---
name: pr-with-evidence
phase: publishing
description: Pushes the task's branch and opens or updates its pull request, with the verification report and the evidence the plan asks for.
---

# pr-with-evidence

Built on the `create-pull-request` skill, for a run with nobody present.

## Applies to

- Repositories hosted on GitHub, with `gh` authenticated.
- Any plan format whose proposal says which evidence the pull request must carry.
  With the `openspec-plan` set, that is `openspec/changes/<task>/proposal.md`.

## Inputs

Beyond what every playbook receives:

- The plan's proposal: the why, its `## Evidence` section (what the pull request
  must show) and, if present, its `## Manual checks for the reviewer`.
- The verification report: the output of `factory finding list <task> --markdown`.
  Paste it as it is; never write that section by hand.
- `pull_request_url` in the task's status: set when the task came back after
  requested changes, and the pull request already exists.
- The review request, when the task came back after requested changes: every point
  the reviewer made. The answers to their questions are in the plan's task list,
  under `Review round <n>`, as lines starting with "Answer:".
- The `create-pull-request` skill, for the title, the template and the rules of each
  section. If it is not available: a Conventional Commits title, and a body with
  Why, What changes, Evidence and Verification sections.

## Steps

1. **Bring the branch up to date and push.**
   - Nothing may be uncommitted.
   - `git fetch origin`. If the base branch moved, rebase the task's branch on
     `origin/<base-branch>`. A conflict you cannot resolve mechanically is a question
     for a human. After a rebase, run the build, test and lint commands again
     (`factory config --json`): a red result is a question for a human, not
     something to fix here.
   - `git push -u origin HEAD`. After a rebase of a branch that was already pushed,
     `git push --force-with-lease`; never a plain force.

2. **Produce the evidence** the proposal's `## Evidence` asks for, in a temporary
   directory outside the repository. Command output is run for real, here, on the
   pushed commit: never written from memory and never taken from a file an earlier
   phase left. What the proposal asks for decides what is produced: where the skill
   asks for more (a before and after from the base branch), add it only when it
   helps a reviewer. Screenshots and videos follow the skill's rules. If the proposal
   says "None", skip this.

3. **Write the body** from the repository's pull request template, or the skill's,
   in a temporary file:
   - why, from the proposal: the problem, not the solution;
   - what changed: decisions and non-obvious effects, not the commit list;
   - the evidence;
   - how it was verified: in the template's section for that ("How I verified it"),
     put what you ran and what you did not check, then the verification report
     pasted below it with its own heading removed. One section, not two;
   - the proposal's manual checks for the reviewer, as a checklist.

   The body always describes the current state of the whole pull request.

4. **Create or update the pull request.**
   - No pull request yet: `gh pr create --base <base-branch> --title … --body-file …`.
     Not as a draft: the task is ready for review. The title is a Conventional
     Commits summary, with a scope only if the repository restricts scopes.
   - It exists: `gh pr edit --title … --body-file …`. Never open a second one. Keep
     what someone else wrote in the body.
   - Attachments (`--attach`) need gh 2.99 or later. With an older gh, put command
     output in the body as text; for images or videos that cannot be attached, that
     is a question for a human.

5. **After requested changes, tell the reviewer.** Editing the description notifies
   nobody. Add one comment (`gh pr comment`) that goes through every point of the
   review request: for a change, how it was addressed, with the commit and the test
   that shows it; for a question, the answer. If verification changed something the
   reviewer did not ask for, say so too. That list goes in the comment, not in the
   description.

6. **Wait for CI** on the pushed commit. Right after creating the pull request there
   may be no checks yet: wait until `gh pr checks` lists some (or a minute passes
   with none, which means the repository has no CI), then `gh pr checks --watch`. Red CI caused by
   the change is fixed here only when the fix is mechanical (formatting, a lint the
   local checks do not run); commit, push and wait again. Anything else is a question
   for a human.

## Results

The branch is pushed and at the local commit, the pull request is open against the
base branch with its description, evidence and verification report, and CI is green.

## When to stop for a human

- No remote, or no permission to push or to open the pull request.
- Evidence that cannot be produced, or cannot be attached.
- A rebase conflict, or checks that go red after the rebase.
- CI that stays red for a reason that is not mechanical.

## Differences from the `create-pull-request` skill

- **No agent label and no AI attribution**, whatever labels the repository has.
- **Never a draft**, and never merge.
- No assignee unless `gh` runs with a person's own credentials (`--assignee @me`).
