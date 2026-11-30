# The phases

Each phase is described with the contract from [phase.md](phase.md). The moves between phases are drawn in [flow.md](flow.md).

| # | Phase | Who | In one line |
|---|---|---|---|
| 1 | Backlog | human | A task is captured. |
| 2 | Planning | agent, with questions | The task becomes an OpenSpec change. |
| 3 | Ready for development | human, waiting | The plan is approved or sent back. |
| 4 | Building | agent, autonomous | The change is implemented. |
| 5 | Verification | agent, autonomous | The implementation is audited and fixed. |
| 6 | Publishing | agent, autonomous | The pull request is prepared and opened. |
| 7 | Ready to review | factory, waiting | Reviews are awaited and acted on. |
| 8 | Merged | factory, waiting | The factory waits for the deploy. |
| 9 | Deployed | none | The task is closed. |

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
| Outcomes | Change validates → Ready for development. |
| Human points | Needs human: a round ends with a batch of questions, answered by id. |
| Limits | None on question rounds. |

## 3. Ready for development

The plan is finished and waits for a human verdict. Nothing is built until it is approved.

| Part | Definition |
|---|---|
| Input | A validated change. |
| Actor and mode | Human, waiting. |
| Deliverable | An approval, or feedback. |
| Gate | A human approved the plan. |
| Outcomes | Approved → Building. Feedback → Planning. |
| Human points | Decision: approve or give feedback. |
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

Prepares everything a reviewer needs and opens the pull request. When a task comes back through this phase after requested changes, it updates the existing pull request instead of opening a new one.

| Part | Definition |
|---|---|
| Input | The verified branch and the verification report. |
| Actor and mode | Agent, autonomous. |
| Deliverable | Branch pushed; pull request open with title, description, verification report and evidence (screenshots, command output, diagrams where relevant). |
| Gate | The pull request exists, its description is complete, and required evidence is attached. |
| Outcomes | PR ready → Ready to review. |
| Human points | Needs human: evidence cannot be produced, or the pull request cannot be opened. |
| Limits | 1 retry. |

## 7. Ready to review

The pull request waits for a review verdict. A verdict is a GitHub review by someone other than the author, or a comment on the pull request whose first line is `/approve` or `/changes <what to change>`, since GitHub does not let an author review their own pull request. A comment command counts only from a trusted author and only if it is newer than the last commit; a comment without a command is discussion. The factory checks for a verdict periodically, keeps CI green, and acts on the verdict. On approval it syncs the specs, archives the change, pushes that commit, waits for CI and merges.

| Part | Definition |
|---|---|
| Input | An open pull request. |
| Actor and mode | Factory, waiting. |
| Deliverable | A review verdict; on approval, specs synced, the change archived and the pull request merged. |
| Gate | Review approved, the change archived, and CI green on the archive commit. The factory then merges. |
| Outcomes | Review approved → Merged. Changes requested → Building. |
| Human points | Decision: a reviewer approves or requests changes, with a GitHub review or a comment command. |
| Limits | None. |

After **changes requested**, the task goes through Building, Verification and Publishing again before returning here. The change is still live at that point, because it is archived only after approval.

## 8. Merged

The code is on the main branch. The factory checks periodically whether it has been deployed.

| Part | Definition |
|---|---|
| Input | A merged pull request. |
| Actor and mode | Factory, waiting. |
| Deliverable | Worktree and branch removed. |
| Gate | The deploy is detected. |
| Outcomes | Deploy detected → Deployed. |
| Human points | None. |
| Limits | None. |

## 9. Deployed

The change is live. Terminal phase.

| Part | Definition |
|---|---|
| Input | A detected deploy. |
| Actor and mode | None. |
| Deliverable | The task is closed. |
| Gate | None. |
| Outcomes | None. |
| Human points | None. |
| Limits | None. |

## Cancelled

Not a phase in the sequence. A human can cancel a task from any phase; its pull request is closed if one exists and its worktree is removed. Its branch is kept, so committed work can be recovered.

## Open points

- How a repository tells the factory that a change is deployed.
- How a task declares which evidence Publishing must attach.
