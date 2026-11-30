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

**State on 2026-11-30:** steps 0 to 4 are done, except the archive step of review, which is still in the `factory-review` skill. Structured questions are built, and planning runs in rounds with nobody present (see [playbooks.md](playbooks.md#planning-in-rounds)). Step 5 is done: the gates run the checks each phase declares, and the binary no longer knows OpenSpec. The first run on the new design is in section 8. Writing the playbooks also answered some items below; they are marked "addressed in a playbook", which means the instruction exists, not that the binary checks it.

Already fixed, so not listed: #17 (the verify skill now names lint) and #24 (a `/approve` or `/changes` comment counts as a verdict).

## 1. Question loop

**Motivation:** needs human is how an autonomous phase pauses for a decision. If the state after an answer is ambiguous, the resuming agent guesses, and a later phase can act on a question that was already settled.

The format of `questions.md` and how an answer refers to a numbered question (#16, #19) are settled in step 0 of the playbooks work. Still open:

- **#16, #19, #20: done.** Questions are records in `questions.json`, asked and answered through the binary by id; an answered question never reads as open, and one left unanswered is handed to the agent's recommendation.
- **Open questions are not checked by the gate.** An agent that asks a question and then reports done, without raising needs human, is not stopped.
- **The board cannot answer yet.** The core has the questions, the answers and the notes; the desktop app is still read-only and shows none of them.
- **#18 The status does not show that a task resumed after an answer.** It looks like a fresh task; only `factory history` shows the answer. The status should carry the answer, or at least say there is one.
- **#21, #22, #23: done for verification.** There is no hand-written report any more (it is rendered from the findings); residue from a decided fix is a new finding; and the verify skill says the decided round applies the decisions without auditing again.
- **`reported` is `null` in the status after a needs-human report.** The flag is the record, but an agent expected the outcome there.

## 2. Publishing

**Motivation:** the publishing gate only checks that a pull request is open, so a task can reach review with red CI, a stale branch or nothing new pushed. Publishing is the last autonomous phase, so what it lets through lands on a human.

- **#25 The task advanced while CI was still running.** Done, if the project declares it: a publishing check such as `"ci green" = "gh pr checks {task}"` fails the gate while CI is red or running, and `pr-with-evidence` waits for CI.
- **#26 The base branch to target.** Addressed in a playbook: the skill hands over the base branch and `pr-with-evidence` targets it. The status still does not print it.
- **#27 A moved base branch.** Addressed in a playbook: `pr-with-evidence` rebases on the base branch and runs the checks again. Still open: whether verification should run again after a rebase that brought in other people's code.
- **#29: done.** The verification report is rendered by `factory finding list <task> --markdown` and pasted in the pull request; the playbook runs the checks again only after a rebase.
- **#39 The gate passes trivially on a returning task.** The pull request is already open, so the gate cannot tell that nothing was pushed. It should check that the remote branch is at the local commit.
- **#14 Evidence has no handoff.** The proposal asks for command output in the pull request; the build agent produced it by hand and it survived only in its final message. Evidence needs a place in the task folder, and a way for a task to declare what is required (also an open point in [phases.md](phases.md) and [roadmap.md](roadmap.md)).
- **The docs promise more than the binary checks.** [phases.md](phases.md) says the gate is "description complete and required evidence attached"; `gate_checker.rs` checks only that the pull request is open. Make one match the other.
- **#28 and #41: addressed in a playbook.** `pr-with-evidence` adds no agent label, falls back when `gh` cannot attach, and puts the answer to each review point in a comment instead of the description.

## 3. Ready to review, merge and after

**Motivation:** this is where the factory acts on a human verdict and then merges. Mistakes here are the costly ones: merging on a stale approval, or asking the human twice for the same thing.

- **#43 "Not stale" uses the wrong time.** The review skill compares the comment's time with the last commit's date, which is when it was committed, not when it was pushed. A commit made earlier and pushed after the approval would look covered. Use the push time, or the commit the comment was made on.
- **#44 The review skill asks the user to confirm before archiving and merging**, even when the verdict is a trusted `/approve`. That is a second approval of the same thing. Decide whether the confirmation stays.
- **#30 The status says the task waits on the factory** while it really waits on a human reviewer.
- **#31 After the merge, the remote branch is left on GitHub and the main checkout is not updated.** Who cleans up is not said.
- **#32 A repository without a deploy has nothing to detect.** Merged needs a way to say "there is no deploy step" so the task closes on its own. Deploy detection itself is not built: the binary has no gate for Merged (roadmap iteration 6).
- **Stale approvals** (from the roadmap): the archive commit lands after approval; a repository that dismisses approvals on new commits would drop it.

## 4. The changes-requested loop

**Motivation:** a task that comes back from review goes through building, verification and publishing again. Nothing in the task record marks it as a second round, so every phase treats it as new: the request gets lost, old reports are stale, and the plan no longer matches the code.

- **#33 A review change that adds behaviour makes the plan stale.** The build skill only says to add a task per point. Nothing says to update the proposal, specs and design, or when the request is large enough to go back to planning. In the run the builder updated them on its own, with no plan approval in between.
- **#34 Whether a review note has the plan's authority is not said.** It conflicts with "never work around a plan gap": a review note is a requirement the plan did not have. Also an open question in the roadmap ("review feedback that contradicts the plan").
- **#35 The review request is lost before verification.** It is the task's note in building and is cleared when the task moves on, so the verifier and the publisher find it only in the history. It should stay on the task for the whole round.
- **#36 The status does not say a task is in a second round, and the request is one flat string.** Several review points are not separate items, and inline comments lose their file and line.
- **#37 `verification.md` and the evidence from the first round are stale in the second.** Say whether a report is overwritten, appended or kept per round, and that evidence must be produced again.
- **#38 What verification audits in a second round is not said:** the whole branch or only the rework. Nothing records the last verified commit.
- **#40 and #42: addressed in a playbook.** `pr-with-evidence` comments on the pull request when rework lands, and `rust-build` adds the rework tasks before it asks OpenSpec what is pending.

A likely common fix for #35 to #38: a round number and a structured review request on the task record, with per-round reports.

## 5. Things the phase skills leave unsaid

- **#12 Formatting is not a declared command, and the gate is not compared with what CI runs.** A project can now declare a format check for building (`checks = { "format" = "cargo fmt --check" }`). Nothing yet makes the gate match CI.
- **A phase with no checks declared has no gate for its plan.** Before, the binary always validated the OpenSpec change and counted ticked tasks. Now a project that forgets to declare those checks passes planning and building on committed work and the build alone. `factory init` could warn, or a playbook could list the checks it requires in its frontmatter.
- **#13 Commit guidance.** The playbook convention covers "commit, do not push". Still unsaid: the commit convention, and one commit or several.
- **#15 Whether documentation outside the task list (the README) is in scope for building.**
- **Verification's gate for findings: done.** The gate fails while a finding waits for a decision or for a decided fix. What it cannot check is that the agent recorded everything it found.
- **A missing playbook is not checked by the gate.** The phase skill refuses to run, but the binary would still let a task be reported done in a phase without a playbook.
- **"Update the plan" is not a decision.** A finding is decided `fix` or `leave`. When the code is right and the plan is stale, the only choice is `leave`.

## 6. Playbook follow-ups, deferred

Part of the playbooks idea, but not needed for the first version.

- **Profiles:** `factory init --profile rust-openspec` writes a matched set of playbooks and checks. Motivation: the planning, building and verification playbooks share a plan format, so they only work as a set.
- **TypeScript playbooks**, from `/typescript:audit-change` and the `typescript-architect` skill.
- **`factory instructions <phase> <task>`:** the binary prints the phase's instructions with the task's paths, note and playbook filled in, as `openspec instructions` does. Motivation: installed skills depend on where a session starts and on the agent runtime (#9, #10). Only worth building if generic phase skills that read the config are not enough.
- **Scaling hints:** whether a playbook may be told the size of the change, or that it runs as a subagent (#8).
- **A tool-neutral way to show the plan** in `factory-next` and for plan approval. The skill no longer names OpenSpec, but it only says "the planning playbook says where the plan is"; and the plan is in a worktree outside the repository, which a human cannot open from a session's file pane.
- **The step that closes the plan before the merge** (`openspec archive`) is still in the `factory-review` skill. It needs a slot: an optional playbook for the review phase, or a section of the planning playbook.
- **Where playbooks are kept.** They are in this repository's `playbooks/` and linked into `~/.factory/playbooks`. Whether they belong here or with the user's other tooling is open.

## 7. Small, independent fixes

- The round counter reads oddly at the cap: `failed gates: 3 (cap 2)`. It means two more rounds after the first failure.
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

**Still open**

- **Not exercised at all:** `factory decide` and `factory finding fixed` (no finding needed a decision), `factory feedback`, a failed gate, the round caps, the review phase.
- **The planning gate cannot tell whether a plan gap was addressed.** It runs the same checks the old plan already passed. The note now tells the approver what to look for; nothing checks that the plan changed.
- **The derived slug is cut mid-phrase** (`let-me-fix-a-typo-in`) and becomes the branch and the plan's name. Drop stop words, or cut where it reads well.
- **The `next:` line after `--advance` reads like "do it again"**: it shows the next phase's commands with no sign that the phase changed hands.
- **`ready-to-review` says it waits on the factory** (#30).
- **The round cap is not explained in the status**: `failed gates: 0 (cap 2)`.
- **Where the plan is, for a driver**: `factory-next` still has to open the planning playbook to find it. A `plan_path` in the status would remove that.
- **Notes can be older than the questions for a moment**: an agent whose first write of `exploration.md` failed wrote it after reporting needs human.
- **The recommendation is printed in full** next to each option in `factory question list`, which doubles its length.
- **`gh` older than 2.99 cannot attach images**, so any task that needs one stops for a human on that machine.
- **The conventions skill on a tiny program**: `rust-architect` assumes layers a single-file program does not have. The audit now says not to raise their absence, but the two automatic fixes of the run rested on soft readings of it.
