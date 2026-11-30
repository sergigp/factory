---
name: rust-build
phase: building
description: Implements an approved OpenSpec change in a Rust project, task by task, following the project's apply guidance and the rust-architect conventions.
---

# rust-build

Adapted from the OpenSpec apply workflow (`/opsx:apply`) for a run with nobody
present.

## Applies to

- Rust projects built with cargo.
- Plans written by the `openspec-plan` playbook: an OpenSpec change named after the
  task, in `openspec/changes/<task>/` in the worktree.

## Inputs

Beyond what every playbook receives:

- `openspec instructions apply --change "<task>" --json`: the context files to read,
  the task list with each task's source path and line, and the project's own apply
  guidance (from `openspec/config.yaml`). That guidance is part of this playbook:
  follow it, except where it tells you to ask, pause, push or open a pull request.
- The plan follows the contract in `openspec-plan`: `design.md` has
  `## Types & Signatures`, `## Call Stack` and `## Test Plan`, and `tasks.md` is a
  walking skeleton followed by one task per test.
- The `rust-architect` skill, for the conventions. If it is not available, use the
  repository's `CLAUDE.md` and the conventions the surrounding code follows.

## Steps

1. **Get the apply instructions** and read every context file they list (proposal,
   specs, design, tasks). If the instructions report the change as blocked or an
   artifact as missing, that is a plan gap: end with it.

2. **When the task has been built before.** The apply instructions do nothing when
   every task is ticked, so a second pass must add its tasks first, then get the
   apply instructions again.
   - **After requested changes** (the task has a review request; its review round
     is `<n>`). A reviewer is a human with the plan's authority, so their request
     changes the plan, and you are the one who changes it, for exactly the points
     requested and nothing else:
     1. For each point that asks for a change, bring the plan in line first: the
        spec, the design (its `## Review`, `## Types & Signatures`, `## Call Stack`
        and `## Test Plan`) and the proposal, wherever they say otherwise. A test the
        request invalidates is changed in the `## Test Plan`; a new one is added
        there. Keep the artifacts agreeing with each other, validate the plan, and
        commit it on its own.
     2. Add one unticked task to `tasks.md` for each such point, in a new section at
        the end named `Review round <n>`. Leave the earlier ticked tasks ticked; where
        one is superseded, add "(changed in review round <n>)" to it.
     3. A point that asks a question and requests no change gets no task. Write the
        answer under the `Review round <n>` heading as a plain line starting with
        "Answer:", quoting the question: publishing sends it to the reviewer.
     4. Then build the tasks. Where the request changes behaviour an existing test
        asserts, that test is the cycle: change its assertion to the new behaviour,
        see it fail, then change the code.

     If a point is too large or too unclear to amend the plan for with confidence
     (it reopens the approach, or contradicts something a human decided in
     planning), that is a plan gap, not something to guess.
   - **After the plan was revised** (the note starts with `plan revised after:`):
     the plan changed since the code was written. Compare what the plan says now
     with what was built: `git log` shows the commits that touched
     `openspec/changes/<task>/` after the last code commit, and `git diff` what they
     changed. For each difference in behaviour, types or tests, add an unticked task
     in a new section `Plan revision <n>`. If the revision only documents what is
     already built, there is nothing to add: say so when you finish, and do not make
     an empty commit.

3. **After a failed gate** (failed rounds above 0): read which checks failed in the
   task's history and fix those first.

4. **Implement the pending tasks in order.** For each:
   - Confirm the checkbox at the task's source path and line still matches its
     description; if not, get the apply instructions again.
   - Make the change, minimal and scoped to the task, following the conventions.
   - Tick it: `- [ ]` to `- [x]`. Only when its behaviour is fully implemented, never
     when it is partial or deferred.
   - Commit, with the repository's commit convention (`git log --oneline -20` shows
     it). The tick goes in the same commit as the work: never a commit that only
     ticks a box. A task with nothing to commit but its tick (a check you ran) is
     ticked in the next commit, or in one last commit for the remaining ticks.

   **The walking skeleton task**: create only the structure and wiring the task
   describes. No real logic yet, even if it looks trivial. If building it shows that
   the design's types, signatures or call stack are wrong, that is a plan gap.

   **Each test task is exactly one red-green-refactor cycle**, in this order:
   1. **Red**: write only the one test the task names, following the testing
      conventions. Run it and confirm it fails on an assertion. A compile error or a
      panic is not a valid red: add the compiling stub the test needs and run it
      again. If it passes at once, the behaviour already exists: keep the test as a
      regression test, skip green and refactor, tick the task, and list every such
      test when you finish.
   2. **Green**: the smallest change to production code that makes this test pass.
      No behaviour that no failing test requires yet; later tasks drive it. Run the
      whole suite: everything passes.
   3. **Refactor**: clean up only the code this cycle touched, without changing
      behaviour. Run the whole suite again. Skip it if nothing needs cleaning.

   Never write production logic before a failing test that requires it, and never
   more than one new test per cycle.

   Every commit builds and passes the tests. The lint is only required to pass at
   the end: a skeleton with fixed-value bodies leaves parameters and variants unused
   until the tasks that use them, so intermediate commits may fail it. Do not
   silence those warnings with attributes; the later tasks remove them.

   A test that passes at once is recorded as such when you finish: the name of each
   one, so that whoever verifies knows which tests were never seen failing.

5. **Checks against the real program.** Run them yourself, exactly as the task
   describes, and tick one only if you did what it says and saw the expected result.
   Never replace a check with an equivalent action and tick it. The plan's contract
   keeps human-only checks out of `tasks.md`; if you find one there, or a task asks
   you to produce evidence for the pull request, that is a plan gap in a plan that
   otherwise builds: finish the other tasks, then raise it as a question for a human
   with "move it to the proposal" as your recommendation.

6. **Run the checks** the factory's gate will run: `factory gate <task>` runs them
   all without moving the task, and `factory config --json` shows the commands. Use
   those commands as declared, not variants of your own. Also run what the project's
   CI runs and the gate does not (`cargo fmt --check` is the usual one). Fix what
   fails.

7. **Leave nothing uncommitted.** Do not push and do not open a pull request:
   publishing does both.

## Results

The work is complete when every task is ticked, the checks pass and everything is
committed.

## When to stop for a human

Where the apply workflow says "pause" or "ask", do this instead:

- **A task is unclear, or two readings are both reasonable**: a question for a human,
  with the readings as options and your recommendation.
- **A task needs work beyond what the specs and tasks describe**, or you are tempted
  to drop, narrow, defer or accept an exception to specified behaviour to get
  through: a plan gap. Never narrow it silently and never work around it.
- **The design's types, signatures or call stack turn out to be wrong** while
  building: a plan gap.
- **An error or blocker you cannot resolve** (a missing credential, a service you
  cannot reach): a question for a human, saying what you tried.

Documentation outside the task list (the README, for example) is in scope only when
a task or the proposal says so.
