# To do: out of scope of the playbooks work

Work that was found but deliberately left out of the playbooks effort, written so that an agent with no other context can pick an item up.

## Context

The factory moves a task through phases (see [phases.md](phases.md) and [flow.md](flow.md)). A deterministic binary (`factory`) owns state, transitions, gates and round caps; one skill per phase (`skills/factory-*`) tells an agent how to do the work.

The first real runs (tasks in the `todo-cli` sample repository, 2026-11-30) produced 44 numbered problems, recorded in [tooling-coupling.md](tooling-coupling.md). Numbers below (`#18`) refer to that list.

About half of them are **coupling**: the phase skills and the gates name specific tools (OpenSpec, `/rust:audit-change`, `create-pull-request`) that were written for a human at the keyboard. Those are being fixed by the playbooks work, summarised next. The other half are **workflow gaps**: things the factory itself leaves unsaid or unchecked, whatever tool runs inside a phase. Those are this file.

### What the playbooks work covers (not to be redone here)

A **playbook** is a markdown file of instructions for one phase of one kind of project (for example a Rust audit for verification). The user declares one per phase in the project's config; the phase skill reads it and follows it under a fixed convention: never ask interactively, commit but do not push, report in the factory's vocabulary. Planned steps:

0. Settle the finding shape, the format of `questions.md`, who writes the verification report, and the config shape.
1. Write the guide, `docs/playbooks.md`.
2. Binary: a `playbook` per phase in the config (replacing `audit_command`), resolved to a file and shown in the status.
3. Verification first: `factory-verify` follows the playbook; `/rust:audit-change` is adapted into a `rust-audit` playbook.
4. The other phase skills and their playbooks (planning, building, publishing, the archive step of review).
5. Binary: gate checks declared per phase, removing the hard-coded OpenSpec checks (`change validates`, `all tasks ticked`).

That work settles #1 to #11, #16 and #19, and most of #13. Everything below is outside it.

**State on 2026-11-30:** steps 0 to 4 are done; the review phase and its archive step were later removed (section 3). Structured questions are built, and planning runs in rounds with nobody present (see [playbooks.md](playbooks.md#planning-in-rounds)). Step 5 is done: the gates run the checks each phase declares, and the binary no longer knows OpenSpec. The first run on the new design is in section 8. Writing the playbooks also answered some items below; they are marked "addressed in a playbook", which means the instruction exists, not that the binary checks it.

Already fixed, so not listed: #17 (the verify skill now names lint) and #24 (a `/approve` or `/changes` comment counts as a verdict).

## 1. Question loop

**Motivation:** needs human is how an autonomous phase pauses for a decision. If the state after an answer is ambiguous, the resuming agent guesses, and a later phase can act on a question that was already settled.

The format of `questions.md` and how an answer refers to a numbered question (#16, #19) are settled in step 0 of the playbooks work. Still open:

- **#16, #19, #20: done.** Questions are records in `questions.json`, asked and answered through the binary by id; an answered question never reads as open, and one left unanswered is handed to the agent's recommendation.
- **Open questions are checked by the gate: done.** Every gate of an agent's phase fails while a question is open.
- **The board answers: done.** The desktop app is a client of the factory server ([server.md](server.md)): its answers and decisions are the server's `answer`.
- **#18 The status does not show that a task resumed after an answer.** It looks like a fresh task; only `factory history` shows the answer. The status should carry the answer, or at least say there is one.
- **#21, #22, #23: done for verification.** There is no hand-written report any more (it is rendered from the findings); residue from a decided fix is a new finding; and the verify skill says the decided round applies the decisions without auditing again.
- **`reported` is `null` in the status after a needs-human report.** `blocked` is the record, but an agent expected the outcome there.

## 2. Publishing

**Motivation:** the publishing gate only checks that a pull request is open, so a task can reach review with red CI, a stale branch or nothing new pushed. Publishing is the last autonomous phase, so what it lets through lands on a human.

- **#25 The task advanced while CI was still running.** Done, if the project declares it: a publishing check such as `"ci green" = "gh pr checks {task}"` fails the gate while CI is red or running, and `pr-with-evidence` waits for CI.
- **#26 The base branch to target.** Addressed in a playbook: the skill hands over the base branch and `pr-with-evidence` targets it. The status still does not print it.
- **#27 A moved base branch.** Addressed in a playbook: `pr-with-evidence` rebases on the base branch and runs the checks again. Still open: whether verification should run again after a rebase that brought in other people's code.
- **#29: done.** The verification report is rendered by `factory finding list <task> --markdown` and pasted in the pull request; the playbook runs the checks again only after a rebase.
- **The publishing gate does not check that the pull request is mergeable.** It only checks that one is open. To add in the binary: the pull request's head is the worktree's `HEAD` (#39), GitHub reports no conflicts, and its checks are green (today only if the project declares a `ci green` check).
- **#39 The gate passes trivially on a returning task.** The pull request is already open, so the gate cannot tell that nothing was pushed. It should check that the remote branch is at the local commit.
- **#14 Evidence has no handoff.** The proposal asks for command output in the pull request; the build agent produced it by hand and it survived only in its final message. Evidence needs a place in the task folder, and a way for a task to declare what is required (also an open point in [phases.md](phases.md) and [roadmap.md](roadmap.md)).
- **The docs promise more than the binary checks.** [phases.md](phases.md) says the gate is "description complete and required evidence attached"; `gate_checker.rs` checks only that the pull request is open. Make one match the other.
- **#28 and #41: addressed in a playbook.** `pr-with-evidence` adds no agent label, falls back when `gh` cannot attach, and puts the answer to each review point in a comment instead of the description.

## 3. Review, merge and deploy: removed

The factory's output is now an open pull request (`published`); a human reviews and merges it, then runs `factory close`. Everything that acted on a review verdict was removed, to be designed again: reading a verdict from a GitHub review or a `/approve`, `/changes` comment, sending requested changes back to building with the request kept on the task, auditing only what came after the last verified commit, archiving the plan and merging after approval, and detecting a deploy. The problems found with that design are #24, #30 to #38, #40 and #42 to #44 in [tooling-coupling.md](tooling-coupling.md).

## 5. Things the phase skills leave unsaid

- **#12 Formatting is not a declared command, and the gate is not compared with what CI runs.** A project can now declare a format check for building (`checks = { "format" = "cargo fmt --check" }`). Nothing yet makes the gate match CI.
- **A phase with no checks declared has no gate for its plan.** Before, the binary always validated the OpenSpec change and counted ticked tasks. Now a project that forgets to declare those checks passes planning and building on committed work and the build alone. `factory init` could warn, or a playbook could list the checks it requires in its frontmatter.
- **#13 Commit guidance.** The playbook convention covers "commit, do not push". Still unsaid: the commit convention, and one commit or several.
- **#15 Whether documentation outside the task list (the README) is in scope for building.**
- **Verification's gate for findings: done.** The gate fails while a finding waits for a decision or for a decided fix. What it cannot check is that the agent recorded everything it found.
- **A missing playbook: done for the server's runs,** whose preflight, the project's readiness, refuses to start while any agent phase has none. An agent driven by hand could still report done there.
- **"Update the plan" is not a decision.** A finding is decided `fix` or `leave`. When the code is right and the plan is stale, the only choice is `leave`.

## 6. Playbook follow-ups, deferred

Part of the playbooks idea, but not needed for the first version.

- **Profiles:** `factory init --profile rust-openspec` writes a matched set of playbooks and checks. Motivation: the planning, building and verification playbooks share a plan format, so they only work as a set.
- **TypeScript playbooks**, from `/typescript:audit-change` and the `typescript-architect` skill.
- **`factory instructions <task>`: done.** The phase skills are compiled into the binary, which sends them as the agent's prompt. The original idea, for the record: the binary prints the phase's instructions with the task's paths, note and playbook filled in, as `openspec instructions` does. Motivation: installed skills depend on where a session starts and on the agent runtime (#9, #10). Only worth building if generic phase skills that read the config are not enough.
- **Scaling hints:** whether a playbook may be told the size of the change, or that it runs as a subagent (#8).
- **A tool-neutral way to show the plan** in `factory-next` and for plan approval. The skill no longer names OpenSpec, but it only says "the planning playbook says where the plan is"; and the plan is in a worktree outside the repository, which a human cannot open from a session's file pane.
- **The step that closes the plan before the merge** (`openspec archive`) is still in the `factory-review` skill. It needs a slot: an optional playbook for the review phase, or a section of the planning playbook.
- **Where playbooks are kept.** They are in this repository's `playbooks/` and linked into `~/.factory/playbooks`. Whether they belong here or with the user's other tooling is open.

## 7. Small, independent fixes

- Lock files of removed tasks stay in the tasks folder.
- The backlog confirmation in `factory-next` and "do not guess" in `factory-plan` both need a clearer rule for when to ask (related to #4).

## 8. From the first run on the new design

Task `let-me-fix-a-typo-in` in `todo-cli`, 2026-11-30: every phase in a fresh subagent, up to an open pull request. The full report is not kept; these are its findings.

**Fixed right after the run**

- The plan lacked the design sections the audit needs, because only another project's OpenSpec configuration asked for them; that cost a whole planning, building and verification loop. The plan's contract is now in the `openspec-plan` playbook, the build cycle in `rust-build`, and a planning check fails a design without it.
- A `plan-gap` finding could never be closed and stayed in the pull request's report. It is now open until a later round marks it fixed.
- A second pass through building after a revised plan looked like a first one. The note now carries `plan revised after: …` to the plan's approval and to building.
- The human's comment could only be found by parsing a history line. It is now `comment` in the status, and a question left to the agent is named in the history.
- Wording: whether a missing contract ends the audit (it does), what "left the questions unanswered" means, what a pushback comment does, scope-drift exemptions, how the review skills are used in the audit, evidence produced only by publishing, no human-only tasks in the task list, no commits that only tick a box.

**Fixed afterwards, in the binary**

- The derived slug skips filler words and never cuts a word in half (`fix-typo-todo-removing-adding`).
- After `--advance`, the output says which phase the task is in now and whose move it is, so the `next:` commands no longer read as "do it again".
- `ready-to-review` waits on a `reviewer`, not on the factory (#30).
- The status says at how many failed gates a human is needed, instead of `(cap 2)`.
- A project can say where its plans go (`plan` under `[planning]`), and the status shows the path as `plan`. The `factory-next` skill does not use it yet.
- `factory question list` marks the recommended option instead of printing it twice.

**Still open**

- **Not exercised at all:** `factory decide` and `factory finding fixed` (no finding needed a decision), `factory feedback`, a failed gate, the round caps, the review phase.
- **The planning gate cannot tell whether a plan gap was addressed.** It runs the same checks the old plan already passed. The note now tells the approver what to look for; nothing checks that the plan changed.
- **Notes can be older than the questions for a moment**: an agent whose first write of `exploration.md` failed wrote it after reporting needs human.
- **`gh` older than 2.99 cannot attach images**, so any task that needs one stops for a human on that machine.
- **The conventions skill on a tiny program**: `rust-architect` assumes layers a single-file program does not have. The audit now says not to raise their absence, but the two automatic fixes of the run rested on soft readings of it.

## 9. From the second run

Task `todos-should-have-priorities-or-something` in `todo-cli`, 2026-11-30: a vague task, a difficult product owner, a rejected plan, a deliberate early report, and the first pass through the changes-requested loop, up to pull request #5. All the fixes from the first run held.

**Fixed right after the run**

- **A review request that changes behaviour had no owner for the plan** (#33, #34). Building changed the code and left the plan saying the opposite; closing that properly cost seven agent rounds and three human steps. Decided: building amends the plan for exactly the requested points, since a reviewer has the plan's authority.
- **The review request was lost between phases** (#35, #36). It is now `review_request` and `review_round` on the task, from the verdict until the task is back in review.
- **A second verification audited the whole branch again** (#38). The task now records the commit verification last passed at, and the audit covers only what came after.
- **`factory answer` resumed a task that was waiting for `factory decide`.** It is refused while a finding waits for a decision, and the status shows the `decide` command.
- **`factory decide` took no comment and left no trace.** It takes one, and every decision is in the history.
- **A decided fix that was really a plan edit could not be applied.** There is a third decision, `plan`, which turns the finding into a plan gap. The audit recommends it for a stale plan, instead of `leave`.
- **A human could not overrule a finding the agent left.** `factory decide` now accepts those too.
- **A failed gate exited 0 and said nothing.** It exits 1, a check that fails silently shows its command, and the status says which checks failed.
- **`plan revised after:` appeared in building for a plan that was never built.** It is carried to building only when the code exists.
- Lock files of removed tasks are deleted; `factory list` fits long slugs; the walking skeleton no longer claims the lint passes on every commit; diagrams are drawn one condition at a time; task list headings carry no numbers; a review point that is a question gets an answer, not a task.

**Still open**

- **Not exercised:** the approval path (archive and merge), a GitHub review instead of a comment command, inline comments, a second `/changes`, a `leave` decision, a request from an untrusted author, the round cap.
- **"design has the contract" cannot require `## Types & Signatures`**: a design that needs it and lacks it passes the plan's gate and fails in verification.
- **Tests added by verification are not in the Test Plan.** The contract now says they are recorded in the findings; whether the plan should be updated is open.
- **`ci green` does not check which commit**: `gh pr checks` right after a push can report the previous run.
- **`factory cancel` says nothing about the worktree it removed or the branch it kept.**
- **`factory finding fixed` prints the whole finding list** on every call. (`factory decide` did too; it is now part of `factory answer`, which prints the task.)
- **Whether the red run of each test cycle happened** rests on the builder's word: 14 of 23 test tasks passed at once in this run.
- **The reviewer sees findings about the factory's own bookkeeping** (a stale plan, a plan gap) in the pull request's verification table.

## 10. Commands and naming

Done, after the first real tasks showed the verbs were uneven:

- `approve` is `build`, and `ready-for-development` is `ready-to-build`: `plan`, `build` and `close` each start what they name.
- `decide` is part of `answer` (`factory answer <task> Q1=a F2=fix "comment"`): one verb for everything a blocked task waits for. Older notes in this file still say `factory decide`.
- "The needs-human flag" is `blocked` on the task, in the status and in the docs. The outcome an agent reports is still `needs-human`.
- `--run` is gone from the human verbs: they only change state, and the server's scheduler starts the agents. `factory run <task>` asks it to start one task now.
- `--advance` is gone from `report`: an agent says how its phase ended and stops, and whoever started it checks the gate. `factory advance` stays for driving a task by hand.
- A run has a preflight, the project's readiness: `git`, the agent's command, the `gh` login, a `timeout_minutes` of at least 1, the programs the project's checks and commands run, and a playbook for every agent phase. `plan` and `build` check it too, before they change anything.
- Task files written before the renames are still read.

Still open:

- **The preflight does not check the tools a playbook needs beyond the declared ones.** The programs the project's checks and commands run are checked now (`openspec` when a check runs it); a tool a playbook tells the agent to use and no check runs is not.
- **A task the scheduler cannot start waits until something asks again, unless its project was not ready.** Done for readiness: a task of a project that is not ready is started by itself once the project is (a playbook installed, `gh` logged in). Any other failure is still shown with why in `factory scheduler status` and tried again only when the task changes or on `factory run`.

- **`factory feedback` only works in `ready-to-build`.** It should work in every phase, published included: after the first real tasks, the moment a human has something to say was most often when reading the pull request, and then the only moves are `close` and `cancel`. To decide before building it:
  - Where the task goes. Feedback on the plan goes back to planning; feedback on the code ("rename this", "this test is flaky") only needs building. Either the human says which, or planning always runs and decides that the plan stands.
  - What happens to an agent that is running the task: refuse while the run lock is held, or stop it.
  - A task that returns after `published` already has an open pull request, and the publishing gate passes without a push (#39).
  - Whether verification audits the whole branch again or only what came after.
