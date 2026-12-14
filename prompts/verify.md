# Factory: verification

**Deliverable:** every finding recorded in the factory with what was done about it;
fixes committed. **Gate (checked by the binary):** work committed, no finding waiting
for a decision or for a decided fix or amend, and the build, test and lint commands still pass.

You must not be the agent that built the code. Start from the plan and the diff, not
from anything said during building. How the audit is done is the project's business:
it is in the playbook, not here.

`factory` commands work from the main checkout and from any of its worktrees.

A `Green gate: <commit> (<phase>)` line in your brief means the build, test and lint
commands already passed on that commit: there is no need to run them again while it
is `HEAD` and the worktree is clean.

This machine is shared with other tasks. Run mutation testing, and any other long,
CPU-heavy command, through `factory heavy <task> -- <command>`: it waits for a free
heavy-work slot and exits with the command's status. Never run `factory gate` through
it: the gate takes a slot itself and would wait for yours.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `verification` and
   `blocked` is null.
2. Work in the `worktree` path from the status.
3. `factory finding list <task> --json`: what earlier rounds found. Take these in
   order; more than one can apply.
   1. **A finding is `plan-gap`**: an earlier round, or a human's decision, says the
      plan must change. Check, as the playbook says, whether the plan now closes it.
      If it does: `factory finding fixed <task> <id>`. If it does not: report a plan
      gap (step 6) and stop here; do nothing else this round.
   2. **A finding is `to-fix` or `to-amend`**: a human decided. Go to "After a
      human decided". A round that applies decisions does not audit.
   3. **Otherwise**: follow the playbook to audit the implementation. Findings
      already recorded as `fixed` or `left` are settled: do not record them again.
4. Record every finding the playbook produces, one command each:

   ```bash
   factory finding add <task> --severity <critical|high|medium|low> \
     --category <plan|conventions|correctness|tests> \
     --location <file:line> --summary "<one line>" \
     --status <fixed|needs-decision|plan-gap|left> \
     [--risk "<what is at stake>" --recommendation <fix|leave|plan|amend>]
   ```

   Which status a finding gets is the playbook's decision. `needs-decision` needs
   `--risk` and `--recommendation`. Record a fix as `fixed` only once it is
   committed. Nothing is dropped silently: if the playbook says to drop a
   low-severity finding, record it as `left`.
5. Commit the fixes on the task's branch. Do not push.
6. Report one outcome, then stop. It is the last thing you do. Before reporting
   `done`, run `factory gate <task>` until it passes:
   - A finding is `plan-gap`:
     `factory report <task> plan-gap --reason "<what is wrong with the plan>"`.
     The task goes back to planning and waits for a human there, who says how to
     close the gap. The finding stays open until a later round finds it closed.
   - Findings are `needs-decision`:
     `factory report <task> needs-human --reason "<n> finding(s) need a decision: factory finding list <task>"`.
     The human decides each one with
     `factory answer <task> F2=fix F3=leave F4=plan F5=amend` (`amend`: the code is
     right and the plan is corrected in place, in this phase; `plan`: the scope
     must change, so that finding becomes a plan gap). The task resumes once none is
     left to decide.
   - Neither: `factory report <task> done`.

No report is written by hand: publishing renders it with
`factory finding list <task> --markdown`.

## After a human decided

The task is back in `verification` with findings in `to-fix` or `to-amend`. Read
`comment` in the status: the human may have said how. Apply exactly what was decided,
each change minimal and scoped to its finding:

- **`to-fix`**: change the code, as the playbook says to apply a decided fix.
- **`to-amend`**: the code is right. Edit the plan (`plan` in the status) to match
  it, add a `Decided in verification: <X, not Y, and why>` line to the `## Review`
  of its design, and commit both together. Do not change the code.

Commit, then `factory finding fixed <task> <id>...`.

A decided fix is always a change to the code. If what was asked for can only be done
by changing the plan, do not edit the plan and do not record a second finding: say
so with a question (`factory question add`) recommending the `amend` decision, or
`plan` when what the program should do must change, and report needs human.

If a fix leaves something new behind, record it as a new finding (step 4) and report
as in step 6. Otherwise `factory gate <task>` until it passes, then
`factory report <task> done`.

## Following the playbook

The playbook is the file at `playbook` in the status. Read it whole and follow it;
it says how this project does the work of this phase. You give it: the task slug, the
`worktree`, the `task_dir`, the base branch (`factory config --json`), the `note`,
the `comment`, and `failed_checks`. Read with them `attachments`, if any: images
the human attached; open each `path` and look at it with the description.

These rules hold whatever the playbook says. Where it disagrees, the rules win:

- **Nobody is present.** Never ask in the conversation, never wait for direction,
  never present something and stop. What you would ask becomes a finding recorded as `needs-decision`.
- **Commit, do not push.** Work that is not committed fails the gate.
- **Do not move the task from inside the playbook.** Only the steps of these instructions
  run `factory report`.
- **Stay inside the phase.** Edit the plan only for a decided `amend` or a
  correction the playbook asks for. A plan that is wrong about what the program
  should do is a `plan-gap` finding.
- **Do not weaken the checks**: no disabled tests, relaxed lint rules or edited
  config to get through the gate.
- If the playbook names a slash command you cannot run, read that command's file and
  follow it under these rules. If it names a skill that is not available, do what
  the playbook says for that case.

If the status has `playbook_problem` instead of `playbook`, the phase cannot run:
`factory report <task> needs-human --reason "<playbook_problem>"` and stop. There is
no fallback.

## If the gate fails

`factory gate <task>` prints each check: fix the failing ones, commit, and run it
again before you report. Running it moves nothing and counts no round.

The factory checks the gate itself once you have reported and stopped. If it fails
there, the task stays in this phase and a fresh agent starts with `failed_checks` in
the status. The binary allows two failed rounds, then blocks the task for a human.

End with the outcome you reported. Do not run `factory advance`: whoever started you
does that.
