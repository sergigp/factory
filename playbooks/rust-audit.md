---
name: rust-audit
phase: verification
description: Audits a Rust change against its design contract, the conventions, correctness and test strength; fixes what is behaviour-preserving and leaves judgement calls to a human.
---

# rust-audit

Adapted from the `/rust:audit-change` command for a run with nobody present.

**Goal: minimise the human's cognitive load.** Everything that can be fixed without
changing behaviour, and that tests protect, is fixed here. Only findings that need a
judgement call reach a human, each with a risk assessment that makes the decision
fast. Never pad the findings: an honest short list beats a thorough-looking one.

## Applies to

- Rust projects built with cargo.
- Plans written by the `openspec-plan` playbook, which states the contract: an
  OpenSpec change named after the task, whose `design.md` has `## Review` and
  `## Test Plan` always, and `## Types & Signatures` and `## Call Stack` when the
  change adds or changes types, ports or flows.

## Inputs

Beyond what every playbook receives:

- The change: `openspec status --change "<task>" --json`, then `proposal.md`,
  `design.md` and `tasks.md` from `artifactPaths.*.existingOutputPaths`.
- The commit verification last passed at, when the task has been verified before
  (after requested changes). See step 2: it limits what is audited.
- The review request, when there is one: what the reviewer asked for.
- The findings already recorded for the task (`factory finding list <task> --json`).
  Never record again something that is already there as `fixed` or `left`: a human
  or an earlier round settled it. A finding still `plan-gap` is from an earlier
  round that sent the task back to planning: see step 1.
- The `rust-architect` skill, for the conventions. If it is not available, use the
  repository's `CLAUDE.md` and the conventions the surrounding code follows, and say
  so in a finding's summary where it mattered. Apply what fits the size of the
  project: a single-file program has no layers or ports to check, and their absence
  is not a finding.
- The `code-review` and `simplify` skills name what passes c and d look for: bugs,
  and code that can be simpler or cheaper. Do those passes yourself, on the patch.
  Do not run the skills as they are: they pick their own diff with git, and
  `simplify` edits code.
- Where `rust-architect` and the repository disagree on a convention the repository
  already follows consistently (how tests are named, for example), the repository
  wins, and it is not a finding.
- `cargo mutants`. If it is not installed, skip pass e, apply no automatic fix (gate
  1 cannot be checked) and record one `tests` finding, `medium`, `left`: "mutation
  testing not run: cargo-mutants is not installed".

## Steps

0. **Run all tests**, including smoke or end-to-end suites if the project has them.
   If a test fails, investigate. If it is a smoke test, rerun it twice to rule out
   flakiness: a test that eventually passes is a `flaky-test` finding, `critical`,
   decide lane. If the tests stay red, record one `critical` `correctness` finding
   as `needs-decision` with what fails and why, and end: nothing is audited on a
   red suite.

1. **Check the contract exists**, before anything else that takes time.
   - `design.md` has no `## Test Plan`, or it adds types, ports or flows and has no
     `## Types & Signatures` or `## Call Stack`: record a `no-contract` finding
     (plan-gap lane) and **end the audit here**. Do not run the passes, do not fix
     anything, do not fabricate a contract comparison: the task goes back to
     planning, and whatever you did would be done again.
   - An earlier round left a finding as `plan-gap`: check whether the plan now closes
     it. If it does, it is settled (the phase skill marks it fixed) and the audit goes
     on. If it does not, end the audit: it is still a plan gap.
   - A contract written after the code, to match it, proves nothing by comparison.
     If the task's history shows the plan was revised after building, say so in the
     summary of any `contract` finding, and do not treat "the design names it" as a
     reason to leave a convention finding (gate 3) for something the first plan did
     not name.

2. **Determine the code in scope.**
   - The declared scope is the files `design.md` names: the path comments in
     `## Types & Signatures`, and any file its other sections name.
   - **First verification of the task**: the diff range is the task's branch against
     the base branch: `git merge-base <base-branch> HEAD`, then
     `git diff <merge-base>...HEAD`.
   - **The task was verified before** (you were given the commit verification last
     passed at): the range is only what came after, `git diff <that commit>...HEAD`.
     Everything before it was audited and its findings are settled: do not audit it
     again, do not raise findings about it, and do not refactor it. The earlier
     findings are context, to recognise what is already known. The mutation run,
     the passes and the automatic lanes all work on this range only. If the range
     has no code changes (the plan alone was revised), there is nothing to audit
     beyond step 1.
   - The work is committed, so never rely on "the current diff", which is empty.
   - Write the diff **once** to a patch file in a temporary directory outside the
     repository (`git diff <merge-base>...HEAD > "$TMPDIR/<task>.patch"`). Every later
     step reads this file; nobody re-derives the range.
   - A source file touched by git but absent from the design, or the reverse, is a
     `scope-drift` finding (decide lane). These are never scope drift: the plan's own
     files under `openspec/`, the test files that hold the tests of `## Test Plan`,
     and documentation that the proposal or a task names.

3. **Run the review passes.** Each returns findings as
   `{file, line_or_area, category, summary}`. Passes a and c also fill the risk
   fields of step 4 (`trigger, likelihood, impact, self_heals, consequence`);
   `confidence` is set by step 5, never self-reported.

   **When you can start subagents and the patch is over ~150 changed lines of code
   and tests (the plan's markdown does not count):** start
   pass e as a background command first, then run passes a to d as separate
   subagents at once. Give each the task, the artifacts read above, the file scope
   and the **patch file path**: the patch is the review target, they must not run
   git to rediscover it. Use these models and efforts when you can choose them:

   | pass | model | effort | why |
   |---|---|---|---|
   | a contract | sonnet | medium | mechanical comparison against design.md |
   | b convention | sonnet | high | checklist against a long skill; attention, not insight |
   | c correctness | opus | high | where bugs are found |
   | d simplify | sonnet | medium | noisy suggestions are filtered by the gates |
   | 5 verify | opus | high | the false-positive filter |
   | 6 auto-test | opus | default | tests must follow the strict testing conventions |
   | 6 auto-fix | sonnet | default | mechanical edits, gate 4 catches breakage |

   **Otherwise** (you cannot start subagents, or the patch is small): run pass e in
   the background and do passes a to d yourself, one after the other.

   a. **Contract-adherence**: compare the code's types, method signatures and call
      flow against `## Types & Signatures` and `## Call Stack`. Flag signatures that
      do not match, calls that do not happen, calls that happen but are not in the
      call stack, types missing or renamed. `category: contract`.

   b. **Convention-adherence**: check the changed files against `rust-architect`
      (layering, naming, fn ordering, port and repository conventions, functional
      style, the deliberate-deviations list). `category: convention`.

   c. **Correctness**: review the patch for bugs, with what `code-review` looks for
      at high effort. `category: correctness`.

   d. **Simplification and efficiency**: review the patch with what `simplify` looks
      for. Review only: nothing is applied here, step 6 owns that.
      `category: simplification`.

   e. **Test strength (mutation testing)**, as a background command, not a subagent:

      ```bash
      cargo mutants --in-diff "$TMPDIR/<task>.patch" --jobs <cores/2> --output "$TMPDIR/<task>-mutants"
      ```

      `--in-diff` restricts mutants to the lines in the patch: never run it on the
      whole crate. Each surviving mutant is a finding with the function and the
      mutation. `category: test-gap`. Keep the full list: step 6 uses it as the
      coverage map.

4. **Dedup, route every finding to a lane, and risk-assess the decide lane.**

   Merge duplicates first: passes overlap. Merge by file and area, keep the finding
   with the most information and the highest-risk category
   (`correctness` > `contract` > `convention` > `simplification`).

   | category | lane |
   |---|---|
   | `correctness`, `contract`, `scope-drift`, `flaky-test` | **decide**: behaviour findings, a human judges |
   | `convention`, `simplification` | **auto-fix**: behaviour-preserving, applied if the gates pass |
   | `test-gap` | **auto-test**: a test is added if the behaviour matches the design |
   | `no-contract` | **plan-gap**: the plan is not usable as a contract |

   Every decide finding carries this assessment. Reject a finding whose fields are
   missing or contradict each other.

   ```
   what:        <defect>. Trigger: given <state>, when <event>, then <outcome>
   likelihood:  L3 routine | L2 realistic | L1 contrived
   impact:      I3 permanent/silent | I2 recoverable | I1 cosmetic
   self_heals:  auto (next run/retry) | manual (restart, re-create, delete) | never
   consequence: <max 2 sentences>
   confidence:  confirmed | plausible
   severity:    <derived, see matrix>
   action:      code-fix | plan-gap | undecided
   ```

   - **Trigger is mandatory.** It must be concrete enough to become a failing test.
     If you cannot write one, it is a smell, not a defect: cap severity at `medium`.
   - **Likelihood is expected frequency in a running deployment over its lifetime**,
     not how hard it is to reproduce on purpose.
     - `L3 routine`: normal path, common input, every run or request.
     - `L2 realistic`: one specific but plausible condition (a restart mid-task, an
       upstream error, a particular state). Will happen over months.
     - `L1 contrived`: several independent unlikely conditions at once, or a state
       the code cannot reach.
   - **Impact is about recoverability, not visibility.**
     - `I3 permanent/silent`: data loss or corruption, wrong state persisted, manual
       repair needed, or nobody is told.
     - `I2 recoverable`: a visible error or failed task; a retry or restart fixes it.
     - `I1 cosmetic`: log noise, wasted work, an ordering nit.
   - **Consistency**: `self_heals: auto` means impact is at most `I2`.
     `self_heals: never` with persisted state means `I3`.
   - **Confidence** is set by step 5. `plausible` caps severity at `medium`.
   - **Severity matrix** (likelihood × impact), never assigned by feel:

     | | I3 | I2 | I1 |
     |---|---|---|---|
     | L3 | critical | high | medium |
     | L2 | critical | high | low |
     | L1 | high | low | low |

   - **Action**: `code-fix` when the design is right and the code is wrong;
     `plan-gap` when a `contract` or `scope-drift` deviation looks intentional or
     reasonable (the design missed a case); `undecided` when it could go either way.

5. **Verify the decide lane independently.** The pass that found an issue is the
   worst judge of whether it is real. For every decide finding above `low`, check
   it adversarially with a fresh view (a new subagent per finding when you can start
   them, opus at high effort; otherwise yourself, after the other passes): trace the
   real code path from `given` to `then`, or write a failing test without committing
   it. The result is `confirmed` with the evidence, `plausible` with what could not
   be established, or `false-positive` with why. A false positive is dropped and not
   recorded; `plausible` re-derives the severity with its cap. Delete the scratch
   tests afterwards.

6. **Execute the automatic lanes.** They only ever produce behaviour-preserving,
   test-protected diffs, which is why they do not wait for a human.

   **Auto-test first**, since it raises the coverage the auto-fix gates rely on.
   Follow the `rust-architect` testing conventions. For each `test-gap` finding:
   - A mutant on logging, a trivial getter or similar non-behaviour: drop it.
   - The behaviour the mutant touches matches `design.md`: write a test that kills
     the mutant.
   - It does not match: do **not** pin it. Reclassify it as `correctness`, fill the
     assessment, decide lane.

   Commit the added tests.

   **Auto-fix next.** Each `convention` or `simplification` finding is applied only
   if all four gates pass; the first failing gate is noted and the finding skipped:
   1. **Protected by tests**: no surviving mutant from pass e (before the tests added
      above) in the code being changed. Unprotected code is never refactored
      automatically.
   2. **No existing test edited**: the fix may add tests but must not change an
      assertion that is there before the fix, whether this task wrote it or an
      earlier one. Needing to means behaviour changed: skip it and reclassify it as
      a decide finding. A finding that is about a test's own assertion (it asserts
      nothing, or the wrong thing) is not an automatic fix: it is a `test-gap`.
   3. **Not a decision**: not on the deliberate-deviations list of `rust-architect`,
      not a type or signature named in `design.md` (that is a plan gap, not a fix),
      and the resulting code follows the conventions.
   4. **Still green**: the test and lint commands the factory's gate runs
      (`factory config --json` shows them; use them as declared) and
      `cargo fmt --check` pass after the fix.

   Gates 1 to 3 are checked per finding. Gate 4 is batched: apply every finding that
   passed 1 to 3, one editor at a time, and run the checks once. Green: all applied.
   Red: revert all, then re-apply one at a time with the checks after each, skipping
   the ones that fail.

   Commit the fixes that were applied.

## Results

Record every finding that survived, with the factory's words:

| From | Severity | Category | Status |
|---|---|---|---|
| auto-fix lane (`convention` or `simplification`), applied | `low` | `conventions` | `fixed` |
| auto-fix lane, skipped at a gate | `low` | `conventions` | `left`, with the gate in the summary |
| auto-test lane, test added | `medium` | `tests` | `fixed` |
| auto-test lane, could not be killed within the conventions | `medium` | `tests` | `needs-decision` |
| decide lane, `critical`, `high` or `medium` | from the matrix | see below | `needs-decision` |
| decide lane, `low` | `low` | see below | `left` |
| `no-contract` | `high` | `plan` | `plan-gap` |

- Decide-lane categories: `correctness` and `flaky-test` are `correctness`;
  `contract` and `scope-drift` are `plan`.
- Start the summary with the audit's own category in brackets when it is narrower
  than the factory's: `[scope-drift] src/cli.rs is not in the design`.
- For `needs-decision`, the risk is the assessment in one line:
  `L2 realistic · I3 permanent · self-heals: never · confirmed. Trigger: given …, when …, then …. If left: …`.
- A `low` decide finding recorded as `left` has no risk field: put the trigger in
  its summary, in one clause.
- The recommendation is `fix` for action `code-fix`. For action `plan-gap` it is
  `plan`: the code is right and the plan is what must change, and the risk says what
  the plan says today and what it would take to bring the code back to it instead.
  Never recommend `leave` for a plan that contradicts the code: left like that, the
  plan is kept as a record of behaviour the code does not have. For `undecided`,
  recommend what is cheaper to undo.
- After requested changes, building has amended the plan for the reviewer's points.
  Pass a checks that it did: a requested change that is in the code and not in the
  plan is a `contract` finding with action `plan-gap`.
- A real defect that the change did not introduce (it is in code the patch does not
  touch) is not this task's to fix: record it as `left`, `low`, with `[pre-existing]`
  at the start of its summary, so a human sees it and can overrule.
- A test gap found by reading, with no surviving mutant behind it, goes through the
  auto-test lane like one found by a mutant.
- A false positive is not recorded. Nothing else is dropped: a `low` finding is
  recorded as `left`, not hidden.

When the task comes back with findings a human decided to fix (`to-fix`), apply each
one directly, minimal and scoped to the finding, without unrelated cleanup, run the
gate-4 checks and commit. Do not run the passes again. A human may also have
overruled a finding you left: it is `to-fix` like any other. If a fix leaves something new
behind (a surviving mutant outside the decided scope, a new deviation), record it as
a new finding by the table above.

## When to stop for a human

- The tests stay red at step 0.
- Any finding recorded as `needs-decision`.
- A check in gate 4 that fails before any automatic fix was applied: the branch
  arrived broken, which building's gate should have caught.

A `plan-gap` finding ends the audit at once and the phase as a plan gap (step 1).
This playbook never edits `design.md`, `tasks.md` or the specs.
