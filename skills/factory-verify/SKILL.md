---
name: factory-verify
description: Verification phase of a factory task. Audits the implementation against the plan, the conventions, correctness and test strength with a fresh view, fixes what is safe to fix and sends judgement calls to a human. Use when a factory task is in `verification`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: verification

**Deliverable:** a verification report listing each finding and what was done about
it; fixes committed. **Gate (checked by the binary):** work committed, and the build,
test and lint commands still pass.

You must not be the agent that built the code. Start from the change and the diff,
not from anything said during building. You work without a human present.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `verification` and
   `needs_human` is null.
2. Work in the `worktree` path from the status.
3. Read `audit_command` from `factory config --json` and run it for
   the change (for example `/rust:audit-change <task>`). If none is configured, audit
   by hand: the diff against the base branch versus the change's design and specs,
   the repository's conventions, correctness, and whether the tests would catch a
   regression.
4. Sort every finding into one of three:
   - **Fixed:** behaviour-preserving and protected by tests. Fix it and commit.
   - **Needs a decision:** changes behaviour, or is a trade-off. Do not decide it.
   - **Plan gap:** the plan itself is wrong or incomplete.
5. Write the report to `<task_dir>/verification.md` (`task_dir` is in the status):
   one line per finding with its severity, where it is, and what was done (fixed,
   left for a decision, plan gap). Say so plainly if there were no findings.
   Publishing puts this report in the pull request.
6. Report one outcome:
   - No open findings: `factory report <task> done --advance`.
   - Findings that need a decision: write them as questions, each with your risk
     assessment and a recommendation, to `<task_dir>/questions.md`, then
     `factory report <task> needs-human --reason "<n> findings need a decision"`.
     The human decides what to fix and what to leave.
   - A plan gap: `factory report <task> plan-gap --reason "<what is wrong>" --advance`.

## After a human answered

If the status shows the task back in `verification` after an answer, read the answer
with `factory history <task>`, apply exactly what was decided, update the report,
commit the code, and `factory report <task> done --advance`.

The binary allows two fix rounds after a failed gate, then raises needs human itself.
