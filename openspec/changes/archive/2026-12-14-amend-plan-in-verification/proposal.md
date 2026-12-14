# Proposal

## Why

Today a finding decided `plan` always sends the task back to planning, even when the code
is right and only the plan's description of it is off. That costs a replan, a
re-approval and a second build pass for no change in code. A lighter decision lets the
verification agent correct the plan in place and carry on.

## What Changes

- New finding decision `amend`, next to `fix`, `leave` and `plan`. `plan` keeps its
  meaning: a real scope change that goes back to planning.
- New finding status `to-amend`: a human decided the plan must be corrected in place and
  the agent has not done it yet. It is open (blocks the `findings settled` gate like
  `to-fix`) and `factory finding fixed` accepts it.
- `factory answer <t> F2=amend` moves a `needs-decision` or `left` finding to `to-amend`;
  the task stays in verification and resumes there. `amend` is refused on a task in
  `revise` or `review`.
- Every "how to decide" hint (`factory finding list`, `next_steps`, the
  `decisions-pending` error) lists `amend`.
- `prompts/verify.md`: a `to-amend` finding is applied by editing the plan to match the
  code, committing it with a `Decided in verification: …` line in the design's
  `## Review`, then `factory finding fixed`. "Never edit the plan" becomes: edit the plan
  only for a decided amend or a correction the playbook allows; a binding change is
  still a plan gap.
- `prompts/build.md`: "Never rewrite the plan to fit the code" becomes: correct the plan
  only as the playbook allows (`Decided while building`); a plan gap in behaviour is
  never worked around.
- Desktop: the findings panel offers "Amend plan" next to the existing choices; the
  `to-amend` status gets its own chip; the fake factory and the e2e fake agent learn it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `findings`: vocabulary, statuses, human decisions, marking fixed, listing hints and the
  revise refusal gain `amend` / `to-amend`.
- `phase-gates`: `findings settled` counts `to-amend` as open.
- `task-lifecycle`: the next step for findings awaiting a decision lists `amend`.
- `agent-runs`: the verification and building instructions allow the plan corrections
  the playbook asks for, and verification applies `to-amend` findings.
- `desktop-task-screen`: the findings panel offers "Amend plan"; the Findings document
  and the settled list show a `to-amend` chip.

## Complexity

**Level:** medium · one new enum variant on each of two domain enums rippling through the
CLI hints, the gate, the prompts, the desktop app and the e2e suite.

## Evidence

A terminal session on a temporary `FACTORY_HOME`: a finding decided `F1=amend` shows
`to-amend`, the gate fails on it, `factory finding fixed` closes it and the task reports
done into publishing. A screenshot of the desktop findings panel with "Amend plan".
