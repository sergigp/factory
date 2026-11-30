# Decoupling the factory from user-defined tooling

Problems found in the first real run (task `mark-todo-done` in the `todo-cli` sample repository, 2026-11-30), to be handled in a later session.

**Update:** the coupling part is now designed: see [playbooks.md](playbooks.md), which settles the "Questions to settle" below. The problems that are not about coupling are tracked in [todo.md](todo.md). This file stays as the record of what was seen.

## The goal

The factory should know phases, gates and outcomes, and nothing about how a given user or repository does the work inside a phase. Today the phase skills name specific tools: the OpenSpec commands, `/rust:audit-change`, an "architect skill", the `create-pull-request` skill. Those tools were written for a human at the keyboard and for one language, so the phase skills inherit both assumptions.

Two things need a design:

1. **How a user declares what runs in each phase**, without the factory knowing the tool (no Rust, and eventually no OpenSpec).
2. **The contract a declared tool must meet** to run inside a phase with nobody present.

## Where the factory is coupled today

| Phase | Names this tool | Declared where |
|---|---|---|
| Planning | `/opsx:propose`, `/opsx:update`, `openspec validate` | hard-coded in `factory-plan`; the validate call is hard-coded in the binary's gate |
| Building | `/opsx:apply`, "its architect skill", ticked tasks in `tasks.md` | hard-coded in `factory-build`; the ticked-tasks check is hard-coded in the binary's gate |
| Verification | the audit command | `audit_command` in the config: the only tool a user can declare today |
| Publishing | `create-pull-request` skill, `gh` | hard-coded in `factory-publish` and in the binary's gate |
| Ready to review | `openspec archive`, `gh` | hard-coded in `factory-next` |

The build, test and lint commands are already declared by the user in the config, and are the model to follow.

## Problems seen in the run

### The wrapped tools assume a human is present

| # | Problem | Seen in |
|---|---|---|
| 1 | `/opsx:apply` says "pause and ask", "wait for guidance", "MUST prompt" in several places. The build skill says nobody is present. Neither says which wins. | building |
| 2 | `/rust:audit-change` says "stop and wait for direction" and "ask the user" (its steps 0, 7, 8). Same conflict. | verification |
| 3 | `/rust:audit-change` says "never commit". The verify skill says fix and commit, and the gate requires the work to be committed. | verification |
| 4 | `/opsx:propose` says to assume minor details and record them. The plan skill says "do not guess requirements". The threshold for asking is not stated. | planning |

### The wrapped tools use their own vocabulary

| # | Problem | Seen in |
|---|---|---|
| 5 | The audit sorts findings into lanes (decide, auto-fix, auto-test, plan-gap). The verify skill has three buckets (fixed, needs a decision, plan gap). There is no mapping; a test gap that cannot be closed within the conventions has no bucket. | verification |
| 6 | The audit treats a design without its four contract sections (`Files`, `Types & Signatures`, `Call Stack`, `Test Plan`) as a plan gap. The plan skill produces the OpenSpec default design. Followed literally, every task returns to planning. | verification |
| 7 | The audit says to drop low-severity findings. The verify skill says one line per finding. | verification |
| 8 | The audit prescribes four parallel subagents plus a verifier per finding, whatever the size of the diff. The verify skill does not say whether that applies when it already runs as a subagent, or for a small diff. | verification |

### The tools cannot be invoked the way the skills say

| # | Problem | Seen in |
|---|---|---|
| 9 | A subagent could not run `/opsx:apply` or the audit command as a slash command. The fallback ("read the command file and follow it by hand") came from the driver's prompt, not from the skills. | building, verification |
| 10 | Project-level commands (`.claude/commands/opsx/`) are only available to a session started in that repository. A driver started elsewhere does not have them. | planning |
| 11 | "Its architect skill" is not resolvable: nothing says which skill, how to find it, or whether it is mandatory. The build agent did not load one. | building |

### Things the phase skills leave unsaid

| # | Problem | Seen in |
|---|---|---|
| 12 | Formatting is not a declared command, and the gate is not compared with what CI runs. A gate can pass while CI fails. | building |
| 13 | No commit guidance: convention, one commit or several, that the ticked `tasks.md` must be in the commit, and not to push. | building |
| 14 | Evidence has no handoff. The proposal asks for command output in the pull request; the build agent produced it by hand and it survived only in its final message. | building → publishing |
| 15 | Whether documentation outside the task list (the README) is in scope is not said. | building |
| 16 | The format of `questions.md` is unspecified, as is whether it is overwritten or appended across rounds, and how an answer refers to a question or option. | verification |
| 17 | The verify skill's gate text mentions build and test, not lint. What the binary checks and what the skill says should come from one place. | verification |

### The question loop, seen when verification resumed after an answer

| # | Problem |
|---|---|
| 18 | The status of a task that came back after an answer looks the same as a fresh one. Only the history shows the answer. The status should carry it. |
| 19 | The answer is free text, not tied to a numbered question or option. Fine with one question, ambiguous with several. |
| 20 | Nothing says what happens to `questions.md` once answered. It was left as is and still reads as open; publishing could pick it up. |
| 21 | The verify skill says "update the report, commit", but the report lives outside the repository and cannot be committed. |
| 22 | Applying a decision "exactly" can leave residue (here, three surviving mutants outside the decided scope). Whether that is a new question or a line in the report is not said. |
| 23 | "Fresh view" and "do not audit again" conflict in the answered round; the driver's prompt settled it, not the skill. |

### Publishing and review, seen when the trial reached a real pull request

| # | Problem |
|---|---|
| 24 | A solo developer cannot get a GitHub verdict: the author of a pull request cannot approve it or request changes on it. Ready to review needs a second way to receive the verdict, for example from the human through the factory. |
| 25 | The publishing gate only checks that the pull request is open. The task advanced while CI was still running. |
| 26 | The publish skill does not say which base branch to target, and the status does not show it. |
| 27 | The publish skill handles a moved task branch, not a moved base branch. The task branch was one commit behind `main`. |
| 28 | The `create-pull-request` skill adds an agent label when the repository has such labels, which conflicts with a no-attribution rule; and its attachments need a newer `gh` than the one installed. Both are examples of a wrapped tool bringing its own rules. |
| 29 | Where the verification report goes in the pull request template, and whether publishing runs build and tests again, is not said. |
| 30 | In ready to review the status says the task waits on the factory, while it really waits on a human reviewer. |
| 31 | After the merge, the task's remote branch is left on GitHub and the main checkout is not updated. Who cleans up is not said. |
| 32 | A repository without a deploy has nothing to detect. Merged needs a way to say "there is no deploy step" so the task closes on its own. |

### The changes-requested loop, seen on the second task

| # | Problem |
|---|---|
| 33 | A review change that adds behaviour makes the plan stale. The build skill only says to add a task per point; nothing says to update the proposal, specs and design, or when the request is large enough to go back to planning. The builder updated them on its own, with no plan approval in between. |
| 34 | That is in tension with "never work around a plan gap": a review note is a requirement the plan did not have. Whether the note has the plan's authority is not said. |
| 35 | The review request is lost before verification. It is the task's note in building and is cleared when the task moves on, so the verifier and the publisher find it only in the history. The request should stay on the task for the whole round. |
| 36 | The status does not say that a task is in a second round, and the request is one flat string: several review points are not separate items, and inline comments lose their file and line. |
| 37 | `verification.md` and the evidence from the first round are stale in the second. Whether a report is overwritten, appended or kept per round is not said, nor that evidence must be produced again. |
| 38 | What verification audits in a second round is not said: the whole branch or only the rework. Nothing records the last verified commit. |
| 39 | The publishing gate passes trivially on a returning task, because the pull request is already open. It cannot tell that nothing was pushed. |
| 40 | The reviewer is not told that the rework landed: editing the description sends no notification, and no skill asks for a comment. |
| 41 | The `create-pull-request` skill says not to list changes since the last review; the publish skill requires saying how each requested point was addressed. |
| 42 | `/opsx:apply` does nothing when every task is already ticked, so the rework tasks must be added before it is called. |
| 43 | "Not stale" compares the comment's time with the last commit's date, which is when it was committed, not when it was pushed. A commit made earlier and pushed after the approval would look covered. The push time, or the commit the comment was made on, is the right reference. |
| 44 | The review skill asks the user to confirm before archiving and merging, even when the verdict is a trusted `/approve`. That is a second approval of the same thing. |

## Questions to settle

- **What a user declares per phase.** One instruction per phase (a command, a skill, a file, free text)? Per repository, per user, or both? What is the default when nothing is declared?
- **The contract for a declared tool.** A proposal to start from: it never asks a question interactively; anything it would ask becomes a needs-human outcome with a written question; it may commit; it reports findings in a structure the factory defines. A tool that does not meet the contract needs an adapter, or cannot run unattended.
- **Who owns the vocabulary.** The factory defines outcomes and the shape of a finding; the declared tool maps to them, not the other way round.
- **Gates that name OpenSpec.** "The change validates" and "all tasks ticked" are OpenSpec checks inside the binary. They could become declared commands like build, test and lint, which is also the path to dropping the OpenSpec dependency.
- **How instructions reach the agent.** Installed skills or commands depend on where a session starts and on the agent runtime. An alternative is the binary serving them, as OpenSpec does with `openspec instructions`: `factory instructions <phase> <task>` would print the phase's instructions with the task's paths, note and declared tools filled in. That works for a subagent, for a headless run and for any agent.
- **Scaling.** Whether a declared tool may be told the size of the change, or that it runs as a subagent.

## Already fixed

Done right after the run, so they are not repeated above: factory state moved out of the repository (which settled where `factory` runs and which config wins), `factory config` shows the declared commands, the status carries the branch, the task's folder and who makes the next move, and the next-step hints are whole commands with `--reason` and `--advance`.

## Noted, but not about coupling

Found in the same run; small, and fixable on their own.

- After a needs-human report, `reported` is `null` in the status. The flag is the record, but an agent expected the outcome there.
- The plan lives in a worktree outside the repository, so a human cannot open it from a session's file pane. Plan review needs a way to show it.
- The backlog confirmation in `factory-next` and "do not guess" in `factory-plan` both need a clearer rule for when to ask.
- The round counter reads oddly at the cap: `failed gates: 3 (cap 2)`. It means two more rounds after the first failure.
- Lock files of removed tasks stay in the tasks folder.
- Exercised by hand on 2026-11-30 and working: a failed gate up to the round cap in building and publishing, a plan gap back to planning, feedback on a plan, cancel refusing uncommitted files, and cancel closing a real pull request while keeping the branch.
- Exercised on 2026-11-30: changes requested on a real pull request, through building, verification and publishing again, updating the same pull request.
