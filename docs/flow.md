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
    review[Ready to review]
    merged[Merged]
    deployed[Deployed]
    cancelled[Cancelled<br/>by a human, from any phase]

    backlog -. you start it .-> planning
    planning -- change validates --> rfd
    rfd -. you approve .-> building
    rfd -. feedback .-> planning
    building -- gate passes --> verification
    building -- plan gap --> planning
    verification -- verified --> publishing
    verification -- plan gap --> planning
    publishing -- PR ready --> review
    review -. review approved .-> merged
    review -. changes requested .-> building
    merged -- deploy detected --> deployed
```

## Transitions

| From | Outcome | To | Kind |
|---|---|---|---|
| Backlog | started | Planning | human |
| Planning | change validates | Ready for development | automatic |
| Ready for development | approved | Building | human |
| Ready for development | feedback | Planning | human |
| Building | gate passes | Verification | automatic |
| Building | plan gap | Planning | automatic |
| Verification | verified | Publishing | automatic |
| Verification | plan gap | Planning | automatic |
| Publishing | PR ready | Ready to review | automatic |
| Ready to review | review approved | Merged | human |
| Ready to review | changes requested | Building | human |
| Merged | deploy detected | Deployed | automatic |
| Any | cancelled | Cancelled | human |

Notes:

- **Review approved:** the decision is human. The factory then archives the change, waits for CI to be green and merges.
- **Plan gap:** the move back to Planning is automatic, and the task arrives with needs human raised.

## Loops inside a phase

These do not change the phase, so they are not arrows.

| Phase | Loop | Cap |
|---|---|---|
| Planning | question and answer rounds with a human | none |
| Building | another round after a failed gate | 2 |
| Verification | fix, then check again | 2 |
| Publishing | retry | 1 |
| Ready to review | fix red CI | none |

Reaching a cap raises needs human.

## Needs human

Needs human is a flag, not a phase. It can be raised in Planning, Building, Verification and Publishing. The task pauses where it is and resumes in the same phase once a human answers.
