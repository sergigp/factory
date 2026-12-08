# The phases

A software factory takes a task from an idea to a merged pull request. A **phase** is where a task is at a given moment. A task is in exactly one phase at a time, and every phase is described with the same contract.

This document defines the vocabulary and the contract, fills the contract in for each phase, and shows how tasks move between them.

## Vocabulary

| Term | Meaning |
|---|---|
| Factory | One per repository. It moves tasks through the phases. |
| Task | One deliverable. A task maps to one worktree, one branch, one plan and one pull request. One slug names all of them. |
| Phase | Where a task is. Exactly one at a time. |
| Deliverable | What exists when a phase ends that did not exist before. |
| Gate | The checks the factory runs itself before a task may leave a phase. |
| Outcome | The result an agent reports when its phase ends: `done`, `plan-gap` or `needs-human`. |
| Transition | A move from one phase to another, decided by the outcome or by a human. |
| Blocked | A state of a task inside its phase, not a phase. The task stays in its phase, with the reason, and resumes there once a human answers. |
| Round | One pass through a loop inside a phase. Loops have a cap. |
| Playbook | How a project does the work of a phase. See [playbooks.md](playbooks.md). |

## The phase contract

Every phase is defined by these seven parts.

- **Input:** what must exist before the phase can start. It is always the deliverable of an earlier phase, or something a human provided.
- **Actor and mode:** who does the work, and how.
  - Agent, autonomous: an agent works without a human present.
  - Agent, with questions: an agent works and is expected to ask a human several times.
  - Human, waiting: nothing happens until a human decides.
- **Deliverable:** what the phase produces. A phase without a deliverable is only a waiting point.
- **Gate:** what the factory checks itself before letting the task leave. A gate is objective: it passes or it fails. An agent saying "done" is not a gate.
- **Outcomes:** the possible results of the phase. Each maps to exactly one transition.
- **Human points:** where a human is involved.
  - Decision: the phase cannot end without a human verdict (start the build, give feedback, approve a pull request).
  - Needs human: the agent cannot go on, or is unsure, and reports `needs-human`. The task is blocked: it pauses in its phase and resumes there after the answer.
- **Limits:** how many rounds a loop inside the phase may take. Reaching the cap blocks the task instead of looping again.

## Overview

| # | Phase | Who | In one line |
|---|---|---|---|
| 1 | Backlog | human | A task is captured. |
| 2 | Planning | agent, with questions | The task becomes a plan. |
| 3 | Ready to build | human, waiting | The plan is approved or sent back. |
| 4 | Building | agent, autonomous | The plan is implemented. |
| 5 | Verification | agent, autonomous | The implementation is audited and fixed. |
| 6 | Publishing | agent, autonomous | The pull request is prepared and opened. |
| 7 | Review | the factory, watching the pull request | The pull request waits for comments, CI, the base branch and, on a human route, an approval. |
| 8 | Revise | agent, autonomous | A round answers comments, resolves conflicts and fixes CI. |
| 9 | Merging | the factory | The pull request is merged. |
| 10 | Closed | none | The task is over. |

What a plan looks like and where it goes is the planning playbook's business. The factory knows no plan format.

A task stored by an earlier version of the factory in the old terminal phase `published` is read as Review.

## Flow

Solid arrows are automatic: an agent reports and the factory checks the gate, or the factory's watch of the pull request decides, and the factory makes the move. Dotted arrows are a human's command, named on the arrow. Agents and watches only run while the factory server is running: its scheduler starts them.

```mermaid
flowchart TD
    backlog[Backlog]
    planning[Planning]
    rtb[Ready to build]
    building[Building]
    verification[Verification]
    publishing[Publishing]
    review[Review]
    revise[Revise]
    merging[Merging]
    closed[Closed]
    cancelled[Cancelled<br/>by a human, from any phase]

    backlog -. factory plan .-> planning
    planning -- gate passes --> rtb
    rtb -. factory build .-> building
    rtb -. factory feedback .-> planning
    building -- gate passes --> verification
    building -- plan gap --> planning
    verification -- gate passes --> publishing
    verification -- plan gap --> planning
    publishing -- gate passes --> review
    review -- comments, conflicts or red CI --> revise
    revise -- gate passes --> review
    review -- ready for its route --> merging
    merging -- merge failed or not ready --> review
    merging -- merged --> closed
    review -- merged or closed on GitHub --> closed
    review -. factory close, once merged .-> closed
```

| From | Outcome | To | Kind |
|---|---|---|---|
| Backlog | `factory plan` | Planning | human |
| Planning | `done`, gate passes | Ready to build | automatic |
| Ready to build | `factory build`: the plan is approved | Building | human |
| Ready to build | `factory feedback` | Planning | human |
| Building | `done`, gate passes | Verification | automatic |
| Building | `plan-gap` | Planning | automatic |
| Verification | `done`, gate passes | Publishing | automatic |
| Verification | `plan-gap` | Planning | automatic |
| Publishing | `done`, gate passes | Review | automatic |
| Review | a comment waits for an outcome, a conflict, or red CI | Revise | automatic (the watch) |
| Revise | `done`, gate passes | Review | automatic |
| Review | ready for its route: green, mergeable, up to date, no comment waiting, and approved if the route is `human` | Merging | automatic (the watch) |
| Merging | merged | Closed | automatic |
| Merging | not ready any more, or `gh pr merge` refused | Review | automatic |
| Review, Merging | the pull request was merged or closed on GitHub | Closed | automatic (the watch) |
| Review, Merging | `factory close`, once merged | Closed | human |
| Any but closed and cancelled | `factory cancel` | Cancelled | human |

Notes:

- **A plan gap** has no gate. The move back to Planning is automatic, and the task arrives blocked: a human says how to close the gap with `factory answer`.
- **Feedback** is only taken in Ready to build today. Taking it in every phase is in [todo.md](todo.md).
- **Once a pull request exists** a task never goes back to planning, building or verification: it moves between Review and Revise, on to Merging, or to Closed or Cancelled.
- **`factory close`** is no longer the normal end: the factory closes a task once it merged its pull request, or saw it merged or closed on GitHub. A person uses it for a task the factory left, such as one blocked in Merging because the cleanup would lose uncommitted files.

### Routes

Each task in Review has a merge route, `auto` or `human`, with its reasons. It is decided when the watch first sees the task and again, before anything else the watch does, whenever the head commit, the reported risks, the findings that ever needed a decision or the comments' `finding` outcomes change (so a finding recorded in a revise round that pushed nothing still counts). Human checks, which cost a command each, run only when one of these changed. A task in Merging has its route brought up to date on the pull request read again just before the merge. It is `human` when any of these applies, each one a reason:

- no complexity was reported;
- `[review] auto_merge` is `never`, or the highest complexity ever reported is above it;
- the pull request changes a file matching a glob of `[review] human_paths`;
- the last report has deploy steps (`--deploy-steps`) or needs a manual rollback (`--manual-rollback`);
- a finding of the task was ever `needs-decision`, even if decided since;
- a comment's `finding` outcome points at a finding above `low`;
- a command of `[review] human_checks` exits non-zero;
- a person forced it (`factory route <task> human`).

Otherwise it is `auto`. The complexity reported is never lowered: the highest of every round counts. A `human` route stays `human`, collecting reasons, until a person runs `factory route <task> auto`, which is refused with `human-route-required` while a rule applies. The pull request carries a `route:auto` or `route:human` label to match.

An `auto` task merges once green. A `human` one also waits for a person's approval after the last push. Each person's standing verdict is their latest submitted review (`APPROVED` or `CHANGES_REQUESTED`; `COMMENTED`, `DISMISSED` and pending reviews decide nothing) or their latest valid `/approve` comment (which `factory approve` posts), whichever is later. The route is approved when at least one person's standing verdict approves the head commit and nobody's standing verdict is a change request of the head commit, so a later `/approve` by the person who asked for changes lifts their request. Bots count for nothing here. The body of an approving review is not a comment that waits for an outcome.

## Gates

Every gate of an agent's phase also checks that no question the task asked is still open. A phase's declared checks are the `checks` of its table in the project's config ([playbooks.md](playbooks.md#declaring-playbooks)).

| Phase | Gate |
|---|---|
| Planning | Questions answered; the checks declared for planning (for example, that the plan validates). None declared, no other check. |
| Building | Questions answered; the work is committed (nothing uncommitted in the worktree, and commits ahead of the base branch); the checks declared for building (for example, that every task of the plan is ticked); the build, test and lint commands. |
| Verification | Questions answered; the work is committed; no finding is `needs-decision`, `to-fix` or `plan-gap`; the checks declared for verification; the build, test and lint commands again, since verification may edit code. |
| Publishing | Questions answered; the branch has an open pull request; the checks declared for publishing (for example, that CI is green). |
| Revise | Questions answered; the work is pushed (the worktree is clean and its head is the pull request's head); every comment of the round has an outcome; no finding is `needs-decision`, `to-fix` or `plan-gap`; the checks declared for revise; the build, test and lint commands. |

Build, test and lint are run only if the project declares them. Review and Merging have no gate: their moves are the factory's own, decided by watching the pull request.

## 1. Backlog

Where tasks wait before any work starts.

| Part | Definition |
|---|---|
| Input | A description from a human of what is wanted. |
| Actor and mode | Human. |
| Deliverable | A task record. |
| Gate | None. |
| Outcomes | `factory plan` → Planning. |
| Human points | Decision: a human starts the task. Until then, `factory edit` rewrites its description, which clears its title so that the title agent makes it again. |
| Limits | None. |

## 2. Planning

Turns the description into a plan that can be built without further questions. This is the phase with the most human interaction: several rounds of questions and answers are expected. Each round runs with nobody present and ends with a batch of questions for a human, or with the plan (see [playbooks.md](playbooks.md#planning-in-rounds)).

| Part | Definition |
|---|---|
| Input | The task's description, or feedback on an earlier plan, or the plan gap that sent it back. |
| Actor and mode | Agent, with questions. |
| Deliverable | A worktree and branch for the task (made by `factory plan`), and a plan committed in it. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Ready to build. |
| Human points | Needs human: a round ends with a batch of questions, answered by id. |
| Limits | None on question rounds; 2 failed gates. |

## 3. Ready to build

The plan is finished and waits for a human verdict. Nothing is built until it is approved.

| Part | Definition |
|---|---|
| Input | A plan that passed planning's gate. |
| Actor and mode | Human, waiting. |
| Deliverable | An approval, or feedback. |
| Gate | None: the human's command is the verdict. |
| Outcomes | `factory build` → Building. `factory feedback` → Planning. |
| Human points | Decision: approve the plan, or send it back. From the command line or the desktop app. |
| Limits | None. |

## 4. Building

Implements the approved plan.

| Part | Definition |
|---|---|
| Input | The approved plan. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Code and tests committed; the plan's progress marks (ticked tasks) up to date. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Verification. Gate fails → another round. `plan-gap` → Planning. |
| Human points | Needs human: the agent is blocked or unsure, or the round cap is reached. |
| Limits | 2 failed gates. |

A **plan gap** means the plan itself is wrong or incomplete, so the task goes back to Planning rather than being worked around.

## 5. Verification

Audits the implementation against the plan, the code conventions, correctness and test strength. It runs in a fresh agent, separate from the one that built the code. It may edit code to fix what it finds.

| Part | Definition |
|---|---|
| Input | The plan and the implementation. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Every finding recorded through the factory; fixes committed. The verification report is rendered from the findings. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Publishing. `plan-gap` → Planning. |
| Human points | Needs human: findings that need a judgement call. The human decides each one: `fix`, `leave` or `plan`. |
| Limits | 2 failed gates. |

## 6. Publishing

Prepares everything a reviewer needs and opens the pull request.

| Part | Definition |
|---|---|
| Input | The verified branch and its findings. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Branch pushed; pull request open with title, description, verification report and evidence where the playbook asks for it; its risk reported with `--complexity <low|medium|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]`. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Review. |
| Human points | Needs human: evidence cannot be produced, or the pull request cannot be opened. |
| Limits | 1 failed gate. |

## 7. Review

The pull request is open and the factory watches it. No agent works here: the server's scheduler reads the pull request with `gh` every `[review] poll_secs` seconds (60 by default) and moves the task itself. The task keeps its worktree and branch until it is closed.

| Part | Definition |
|---|---|
| Input | An open pull request. |
| Actor and mode | The factory, watching the pull request. It waits on the pull request, or on a person when the route is `human` and nobody approved yet. |
| Deliverable | A pull request ready for its route, or the reasons for a revise round. |
| Gate | None: the watch decides. |
| Outcomes | Comments waiting for an outcome, conflicts with the base branch, or a red check → Revise, with every reason of the round at once (`rebase`, `ci`, `comments`). Green, mergeable, up to date, no comment waiting and, for a `human` route, approved after the last push → Merging. Merged or closed on GitHub → Closed. Only behind its base branch, with no conflict: the factory rebases the branch and force-pushes it with lease itself, with no agent and no round; a rebase that stops on a conflict or on uncommitted files, or a push the lease refuses, → Revise (`rebase`), and any other git failure (a fetch that fails, a missing worktree) fails the watch instead. |
| Human points | Decision: approve a `human` route (`factory approve`, or an approval on GitHub); force or relax the route (`factory route`). Needs human: the round cap is reached, or a merge failed. |
| Limits | `[review] max_rounds` revise rounds (3 by default), counted since the task entered Review from Publishing or a person last answered it. |

Pending checks, and a mergeability GitHub has not computed yet, are no reason: the task waits, and its status says for what (`checks`, `mergeability` or `approval`).

## 8. Revise

A round on the pull request: answers its comments, resolves conflicts with the base branch, fixes red CI, and pushes.

| Part | Definition |
|---|---|
| Input | The round's number and reasons, and each comment of the round (id, author, person or bot, file and line, body), given in the agent's instructions. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Fixes committed and pushed (a rebase force-pushed with lease); an outcome for every comment of the round, recorded with `factory comment` (`done`, `question`, `follow-up` or `finding`), the reply posted by the factory with `--reply`; the round's risk reported with `--complexity`. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Review. |
| Human points | Needs human: the agent asks a question, or cannot go on. |
| Limits | 2 failed gates. |

A `follow-up` outcome creates a backlog task linked to this one. A finding recorded here, or a comment's `finding` outcome above `low`, makes the route `human`.

## 9. Merging

The factory merges the pull request. No agent works here.

| Part | Definition |
|---|---|
| Input | A pull request the watch found ready for its route. |
| Actor and mode | The factory. |
| Deliverable | The pull request merged, with `[merging] method` (`squash`, `merge` or `rebase`; by default the first the repository allows, in that order), pinned to the head commit it checked; then the worktree and branch removed. |
| Gate | None: the factory reads the pull request again first, and goes back to Review if it is no longer ready. |
| Outcomes | Merged → Closed. No longer ready → Review. `gh pr merge` refused → Review, blocked; never retried until a person answers. |
| Human points | Needs human: the merge failed, or the cleanup found uncommitted files in the worktree, or a branch not at the pull request's head (commits made after it would be lost); the task stays blocked in Merging, and once a person dealt with them, `factory close` ends it. |
| Limits | None. |

## 10. Closed

Terminal phase. The worktree and the branch are removed on entry.

## Cancelled

Not a phase in the sequence. A human can cancel a task from any phase that is not terminal, at any moment: an agent the server has at work on it is stopped first (with whatever it started), with no stall counted. Its worktree is removed and its open pull request is closed. Its branch is kept, so committed work can be recovered. Uncommitted files stop the cancel unless `--force`.

## Loops inside a phase

These do not change the phase, so they are not arrows.

| Phase | Loop | Cap |
|---|---|---|
| Planning | question and answer rounds with a human | none |
| Planning | another round after a failed gate | 2 |
| Building | another round after a failed gate | 2 |
| Verification | another round after a failed gate | 2 |
| Publishing | another round after a failed gate | 1 |
| Revise | another round after a failed gate | 2 |
| Review ⇄ Revise | revise rounds on the pull request (`[review] max_rounds`) | 3 by default |

An agent that ends without reporting an outcome counts as a round too. Reaching a cap blocks the task. The review ⇄ revise cap blocks it in Review, with `round cap reached in review: <n> revise round(s); <reasons>`; answering it resets the count, and the next watch starts a round. Each revise round also has a number that is never reset: the instructions, the comments handed to the round and the `comments answered` check all use it, so an answered task does not hand the agent comments of earlier rounds.

## Blocked

A task is blocked in Planning, Building, Verification, Publishing, Review, Revise or Merging when:

- its agent reports `needs-human`;
- a round cap is reached, the review ⇄ revise cap included;
- it arrives in Planning after a plan gap;
- its worktree is missing;
- the factory's merge failed (blocked in Review), or the cleanup after a merge found uncommitted files or a branch not at the pull request's head (blocked in Merging).

It carries the reason, pauses where it is, and resumes in the same phase once a human runs `factory answer`: with answers to every open question (`Q1=a`), decisions on its findings (`F2=fix`), or just a comment when nothing is open.

## Not built

Detecting a deploy is not part of the factory: its output is a merged pull request. See [todo.md](todo.md#not-built).

## Open points

- How a task declares which evidence Publishing must attach. See [todo.md](todo.md).
