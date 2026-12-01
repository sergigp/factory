# What a phase is

A software factory takes a task from an idea to an open pull request. A **phase** is where a task is at a given moment. A task is in exactly one phase at a time, and every phase is described with the same contract.

This document defines the vocabulary and the contract. [phases.md](phases.md) fills the contract in for each phase, and [flow.md](flow.md) shows how tasks move between them.

## Vocabulary

| Term | Meaning |
|---|---|
| Factory | One per repository. It moves tasks through the phases. |
| Task | One deliverable. A task maps to one worktree, one branch, one OpenSpec change and one pull request. |
| Phase | Where a task is. Exactly one at a time. |
| Deliverable | What exists when a phase ends that did not exist before. |
| Gate | The check the factory performs itself before a task may leave a phase. |
| Outcome | The result a phase reports when it ends. |
| Transition | A move from one phase to another, decided by the outcome. |
| Blocked | A state of a task inside its phase, not a phase. The task stays in its phase, with the reason, and resumes there once a human answers. An agent blocks its task by reporting the outcome `needs-human`. |
| Round | One pass through a loop inside a phase. Loops have a cap. |

## The phase contract

Every phase is defined by these seven parts.

### Input

What must exist before the phase can start. It is always the deliverable of an earlier phase, or something a human provided.

### Actor and mode

Who does the work, and how:

- **Agent, autonomous:** an agent works without a human present.
- **Agent, with questions:** an agent works and is expected to ask a human several times.
- **Human, waiting:** nothing happens until a human decides.
- **Factory, waiting:** the factory watches for an external event.

### Deliverable

What the phase produces. A phase without a deliverable is only a waiting point; its output is a decision or an observed event.

### Gate

What the factory checks itself before letting the task leave. A gate is objective: it passes or it fails. An agent saying "done" is not a gate.

### Outcomes

The possible results of the phase. Each outcome maps to exactly one transition.

### Human points

Where a human is involved. There are two kinds:

- **Decision:** the phase cannot end without a human verdict (start the build, give feedback).
- **Needs human:** the agent cannot go on, or is unsure, and reports `needs-human`. The task is blocked: it pauses in its phase and resumes there after the answer.

### Limits

How many rounds a loop inside the phase may take. Reaching the cap blocks the task instead of looping again.

## Two kinds of transition

- **Automatic:** the factory moves the task as soon as the gate passes or an outcome is reported.
- **Human:** the task moves only after a human decides.

A task can also be **cancelled** by a human from any phase.
