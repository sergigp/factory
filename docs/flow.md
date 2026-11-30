# Flow

How a task moves between phases. The phases are defined in [phases.md](phases.md) and the terms in [phase.md](phase.md).

Solid arrows are automatic: the factory makes the move. Dotted arrows need a human decision.

```mermaid
flowchart TD
    backlog[Backlog]
    planning[Planning]
    rfd[Ready for development]
    building[Building]
    verification[Verification]
    publishing[Publishing]
    published[Published]
    closed[Closed]
    cancelled[Cancelled<br/>by a human, from any phase]

    backlog -. you start it .-> planning
    planning -- plan validates --> rfd
    rfd -. you approve .-> building
    rfd -. feedback .-> planning
    building -- gate passes --> verification
    building -- plan gap --> planning
    verification -- verified --> publishing
    verification -- plan gap --> planning
    publishing -- PR open --> published
    published -. you merged it .-> closed
```

## Transitions

| From | Outcome | To | Kind |
|---|---|---|---|
| Backlog | started | Planning | human |
| Planning | plan validates | Ready for development | automatic |
| Ready for development | approved | Building | human |
| Ready for development | feedback | Planning | human |
| Building | gate passes | Verification | automatic |
| Building | plan gap | Planning | automatic |
| Verification | verified | Publishing | automatic |
| Verification | plan gap | Planning | automatic |
| Publishing | PR open | Published | automatic |
| Published | closed | Closed | human |
| Any | cancelled | Cancelled | human |

Notes:

- **Published:** the factory's part ends with an open pull request. Reviewing and merging it happens on GitHub, by a human. `factory close` then removes the worktree and the branch.
- **Plan gap:** the move back to Planning is automatic, and the task arrives with needs human raised.

## Loops inside a phase

These do not change the phase, so they are not arrows.

| Phase | Loop | Cap |
|---|---|---|
| Planning | question and answer rounds with a human | none |
| Planning | another round after a failed gate | 2 |
| Building | another round after a failed gate | 2 |
| Verification | fix, then check again | 2 |
| Publishing | retry | 1 |

An agent that ends without reporting an outcome counts as a round too. Reaching a cap raises needs human.

## Needs human

Needs human is a flag, not a phase. It can be raised in Planning, Building, Verification and Publishing. The task pauses where it is and resumes in the same phase once a human answers.
