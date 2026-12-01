# The phases

Each phase is described with the contract from [phase.md](phase.md). The moves between phases are drawn in [flow.md](flow.md).

| # | Phase | Who | In one line |
|---|---|---|---|
| 1 | Backlog | human | A task is captured. |
| 2 | Planning | agent, with questions | The task becomes an OpenSpec change. |
| 3 | Ready to build | human, waiting | The plan is approved or sent back. |
| 4 | Building | agent, autonomous | The change is implemented. |
| 5 | Verification | agent, autonomous | The implementation is audited and fixed. |
| 6 | Publishing | agent, autonomous | The pull request is prepared and opened. |
| 7 | Published | none | The pull request is open; a human reviews and merges it. |
| 8 | Closed | none | The task is over. |

## 1. Backlog

Where tasks wait before any work starts.

| Part | Definition |
|---|---|
| Input | A prompt from a human describing what is wanted. |
| Actor and mode | Human. |
| Deliverable | A task record. |
| Gate | None. |
| Outcomes | Planned → Planning. |
| Human points | Decision: a human starts the task. |
| Limits | None. |

## 2. Planning

Turns the prompt into a plan that can be built without further questions. This is the phase with the most human interaction: several rounds of questions and answers are expected. Each round runs with nobody present and ends with a batch of questions for a human, or with the plan (see [playbooks.md](playbooks.md#planning-in-rounds)).

| Part | Definition |
|---|---|
| Input | The task prompt, or feedback on an earlier plan. |
| Actor and mode | Agent, with questions. |
| Deliverable | A worktree and branch for the task, and an OpenSpec change. |
| Gate | The change validates. |
| Outcomes | Change validates → Ready to build. |
| Human points | Needs human: a round ends with a batch of questions, answered by id. |
| Limits | None on question rounds; 2 rounds after a failed gate. |

## 3. Ready to build

The plan is finished and waits for a human verdict. Nothing is built until it is approved.

| Part | Definition |
|---|---|
| Input | A validated change. |
| Actor and mode | Human, waiting. |
| Deliverable | An approval, or feedback. |
| Gate | A human approved the plan. |
| Outcomes | Approved → Building. Feedback → Planning. |
| Human points | Decision: `factory build` approves the plan and starts the build; `factory feedback` sends it back. |
| Limits | None. |

## 4. Building

Implements the approved change.

| Part | Definition |
|---|---|
| Input | The approved change, or review comments on an earlier implementation. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Code and tests committed; every task in the change ticked. |
| Gate | All tasks ticked; build, tests and lint pass. |
| Outcomes | Gate passes → Verification. Gate fails → another round. Plan gap → Planning. |
| Human points | Needs human: the agent is blocked or unsure, or the round cap is reached. |
| Limits | 2 rounds after a failed gate. |

A **plan gap** means the plan itself is wrong or incomplete, so the task goes back to Planning rather than being worked around.

## 5. Verification

Audits the implementation against the plan, the code conventions, correctness and test strength. It runs with a fresh view, separate from the agent that built the code. It may edit code to fix what it finds.

| Part | Definition |
|---|---|
| Input | The change and the implementation. |
| Actor and mode | Agent, autonomous. |
| Deliverable | A verification report listing each finding and what was done about it; fixes committed. |
| Gate | No open findings; build, tests and lint still pass. |
| Outcomes | Verified → Publishing. Plan gap → Planning. |
| Human points | Needs human: findings that need a judgement call. The human decides what to fix and what to leave. |
| Limits | 2 fix rounds. |

## 6. Publishing

Prepares everything a reviewer needs and opens the pull request.

| Part | Definition |
|---|---|
| Input | The verified branch and the verification report. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Branch pushed; pull request open with title, description, verification report and evidence (screenshots, command output, diagrams where relevant). |
| Gate | The pull request is open. |
| Outcomes | PR open → Published. |
| Human points | Needs human: evidence cannot be produced, or the pull request cannot be opened. |
| Limits | 1 retry. |

## 7. Published

The factory's part is done: the pull request is open. A human reviews and merges it on GitHub. The task keeps its worktree and branch until it is closed.

| Part | Definition |
|---|---|
| Input | An open pull request. |
| Actor and mode | None. |
| Deliverable | None. |
| Gate | The pull request is merged, checked when a human closes the task. |
| Outcomes | Closed → Closed. |
| Human points | Decision: a human merges the pull request and closes the task. |
| Limits | None. |

## 8. Closed

Terminal phase. The worktree and the branch are removed on entry.

## Cancelled

Not a phase in the sequence. A human can cancel a task from any phase; its pull request is closed if one exists and its worktree is removed. Its branch is kept, so committed work can be recovered.

## Not built

Acting on a review verdict, merging, and detecting a deploy were removed from the factory for now: its output is a pull request. See [todo.md](todo.md).

## Open points

- How a task declares which evidence Publishing must attach.
