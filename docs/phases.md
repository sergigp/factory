# The phases

A software factory takes a task from an idea to an open pull request. A **phase** is where a task is at a given moment. A task is in exactly one phase at a time, and every phase is described with the same contract.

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
  - Decision: the phase cannot end without a human verdict (start the build, give feedback, close).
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
| 7 | Published | none | The pull request is open; a human reviews and merges it. |
| 8 | Closed | none | The task is over. |

What a plan looks like and where it goes is the planning playbook's business. The factory knows no plan format.

## Flow

Solid arrows are automatic: an agent reports, the factory checks the gate and makes the move. Dotted arrows are a human's command, named on the arrow. Agents only work while the factory server is running: its scheduler starts them.

```mermaid
flowchart TD
    backlog[Backlog]
    planning[Planning]
    rtb[Ready to build]
    building[Building]
    verification[Verification]
    publishing[Publishing]
    published[Published]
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
    publishing -- gate passes --> published
    published -. factory close .-> closed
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
| Publishing | `done`, gate passes | Published | automatic |
| Published | `factory close`, once merged | Closed | human |
| Any but closed and cancelled | `factory cancel` | Cancelled | human |

Notes:

- **A plan gap** has no gate. The move back to Planning is automatic, and the task arrives blocked: a human says how to close the gap with `factory answer`.
- **Feedback** is only taken in Ready to build today. Taking it in every phase is in [todo.md](todo.md).
- **Published:** the factory's part ends with an open pull request. Reviewing and merging it happens on GitHub, by a human.

## Gates

Every gate of an agent's phase also checks that no question the task asked is still open. A phase's declared checks are the `checks` of its table in the project's config ([playbooks.md](playbooks.md#declaring-playbooks)).

| Phase | Gate |
|---|---|
| Planning | Questions answered; the checks declared for planning (for example, that the plan validates). None declared, no other check. |
| Building | Questions answered; the work is committed (nothing uncommitted in the worktree, and commits ahead of the base branch); the checks declared for building (for example, that every task of the plan is ticked); the build, test and lint commands. |
| Verification | Questions answered; the work is committed; no finding is `needs-decision`, `to-fix` or `plan-gap`; the checks declared for verification; the build, test and lint commands again, since verification may edit code. |
| Publishing | Questions answered; the branch has an open pull request; the checks declared for publishing (for example, that CI is green). |

Build, test and lint are run only if the project declares them.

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
| Deliverable | Branch pushed; pull request open with title, description, verification report and evidence where the playbook asks for it. |
| Gate | See [Gates](#gates). |
| Outcomes | `done` → Published. |
| Human points | Needs human: evidence cannot be produced, or the pull request cannot be opened. |
| Limits | 1 failed gate. |

## 7. Published

The factory's part is done: the pull request is open. A human reviews and merges it on GitHub. The task keeps its worktree and branch until it is closed.

| Part | Definition |
|---|---|
| Input | An open pull request. |
| Actor and mode | None: the factory waits on nobody. The review and the merge happen on GitHub. |
| Deliverable | None. |
| Gate | None. `factory close` refuses until the pull request is merged, and while the worktree has uncommitted files. |
| Outcomes | `factory close` → Closed. |
| Human points | Decision: a human merges the pull request and closes the task. |
| Limits | None. |

## 8. Closed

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

An agent that ends without reporting an outcome counts as a round too. Reaching a cap blocks the task.

## Blocked

A task is blocked in Planning, Building, Verification or Publishing when:

- its agent reports `needs-human`;
- a round cap is reached;
- it arrives in Planning after a plan gap;
- its worktree is missing.

It carries the reason, pauses where it is, and resumes in the same phase once a human runs `factory answer`: with answers to every open question (`Q1=a`), decisions on its findings (`F2=fix`), or just a comment when nothing is open.

## Not built

Acting on a review verdict, merging, and detecting a deploy are not part of the factory: its output is a pull request. See [roadmap.md](roadmap.md).

## Open points

- How a task declares which evidence Publishing must attach. See [todo.md](todo.md).
