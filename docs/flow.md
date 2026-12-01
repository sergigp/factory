# Flow

How a task moves between phases. The phases are defined in [phases.md](phases.md) and the terms in [phase.md](phase.md).

Solid arrows are automatic: an agent reports, the factory checks the gate and makes the move. Dotted arrows are a human's command, named on the arrow. Agents only work while the factory server is running: it starts them.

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
    planning -- plan validates --> rtb
    rtb -. factory build .-> building
    rtb -. factory feedback .-> planning
    building -- gate passes --> verification
    building -- plan gap --> planning
    verification -- verified --> publishing
    verification -- plan gap --> planning
    publishing -- PR open --> published
    published -. factory close .-> closed
```

## Transitions

| From | Outcome | To | Kind |
|---|---|---|---|
| Backlog | `factory plan` | Planning | human |
| Planning | plan validates | Ready to build | automatic |
| Ready to build | `factory build`: the plan is approved | Building | human |
| Ready to build | `factory feedback` | Planning | human |
| Building | gate passes | Verification | automatic |
| Building | plan gap | Planning | automatic |
| Verification | verified | Publishing | automatic |
| Verification | plan gap | Planning | automatic |
| Publishing | PR open | Published | automatic |
| Published | `factory close`, once merged | Closed | human |
| Any | `factory cancel` | Cancelled | human |

Notes:

- **Published:** the factory's part ends with an open pull request. Reviewing and merging it happens on GitHub, by a human. `factory close` then removes the worktree and the branch.
- **Plan gap:** the move back to Planning is automatic, and the task arrives blocked: a human says how to close the gap with `factory answer`.
- **Feedback** is only taken in Ready to build today. Taking it in every phase is in [todo.md](todo.md).

## Loops inside a phase

These do not change the phase, so they are not arrows.

| Phase | Loop | Cap |
|---|---|---|
| Planning | question and answer rounds with a human | none |
| Planning | another round after a failed gate | 2 |
| Building | another round after a failed gate | 2 |
| Verification | fix, then check again | 2 |
| Publishing | retry | 1 |

An agent that ends without reporting an outcome counts as a round too. Reaching a cap blocks the task.

## Blocked

Blocked is a state of a task inside its phase, not a phase. A task is blocked in Planning, Building, Verification or Publishing when its agent reports `needs-human`, when a round cap is reached, or when it arrives in Planning after a plan gap. It carries the reason, pauses where it is, and resumes in the same phase once a human runs `factory answer`: with answers to its questions (`Q1=a`), decisions on its findings (`F2=fix`), or just a comment.
