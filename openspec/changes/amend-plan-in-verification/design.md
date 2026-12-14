## Review

- A finding can be decided `amend`: the code is right, the plan is corrected in place and the task stays in verification. Example: `factory answer t F2=amend` → F2 is `to-amend`, the next verification round edits `design.md`, commits it with a `Decided in verification: …` line, runs `factory finding fixed t F2` and reports done into publishing.
- A new status `to-amend`, not reusing `to-fix`: the agent must know whether to change the code or the plan, and the board must say which.
- `plan` keeps sending the task back to planning, for scope changes; its desktop label changes from "The code is right, change the plan" (now amend's meaning) to a plan-again wording.
- `amend` is refused in `revise`/`review` with the existing `plan-not-allowed` code and an amend-specific message, not a new error code: a task with a pull request has a settled plan, and no prompt handles `to-amend` there.
- `to-amend` recorded by an agent is refused with `recorded-as-to-fix`, like `to-fix`: only a human's decision gives it.
- Prompts: `verify.md` applies `to-amend` and allows the playbook's plan corrections; `build.md` allows `Decided while building` corrections; a plan gap in behaviour stays forbidden to work around in both.
- Public types: `Decision::Amend`, `FindingStatus::ToAmend`, `FindingError::AmendNotAllowed`. Wire words `amend`, `to-amend`.
- Storage: `findings.json` may hold `to-amend` / `amend`; existing files read unchanged; no route changes. Out of scope: auto-approving revised plans, lightweight plans; the playbooks' own text (sergigp/factory-playbooks#5).
- Assumptions: the status word `to-amend`; desktop labels "Amend plan" (from the brief), the plan-again and to-amend chip wordings; amend refused in revise.
- Risk: an agent may "amend" a binding detail; `verify.md` keeps the rule that a binding change is a plan gap.
- Decided in verification: the cli spec's Interactive answer requirement lists `amend` among the finding decisions, recommended one first (F8; added by hand, since a `to-fix` finding cannot be re-decided `amend` yet).
- Decided while building: `FindingError::RecordedAsToFix` carries the refused status, not a unit variant, so the message can name `to-amend`.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Finding status after a human's decision
---
stateDiagram-v2
    classDef new fill:#d4f5d4,stroke:#2e7d32,color:#000
    classDef changed fill:#fff1c2,stroke:#b58900,color:#000
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4,color:#000

    NeedsDecision --> ToFix: fix
    NeedsDecision --> Left: leave
    NeedsDecision --> PlanGap: plan
    NeedsDecision --> ToAmend: amend
    Left --> ToFix: fix
    Left --> PlanGap: plan
    Left --> ToAmend: amend
    ToFix --> Fixed: finding fixed
    PlanGap --> Fixed: finding fixed
    ToAmend --> Fixed: finding fixed (plan amended)

    class ToAmend new
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/finding/decision.rs
pub enum Decision {
    Fix,
    Leave,
    Plan,
    /// The code is right and the plan is corrected in place, in verification.
    Amend,
}

impl Decision {
    pub const ALL: [Decision; 4];
}
```

```rust
// crates/factory-core/src/domain/finding/finding_status.rs
pub enum FindingStatus {
    Fixed,
    NeedsDecision,
    PlanGap,
    Left,
    ToFix,
    /// A human decided to amend the plan and the agent has not done it yet.
    ToAmend,
}

impl FindingStatus {
    pub const ALL: [FindingStatus; 6];
    /// Now also true for ToAmend.
    pub fn is_open(self) -> bool;
}
```

```rust
// crates/factory-core/src/domain/finding/finding.rs
impl Finding {
    /// Refuses ToAmend as it refuses ToFix.
    pub fn record(id: FindingId, draft: FindingDraft) -> Result<Self, FindingError>;
    /// Amend, like Plan, is refused in Review and Revise.
    pub fn ensure_decidable(decision: Decision, phase: Phase) -> Result<(), FindingError>;
    /// NeedsDecision | Left + Amend -> ToAmend.
    pub fn decide(self, decision: Decision) -> Result<Self, FindingError>;
    /// Accepts ToFix, ToAmend and PlanGap.
    pub fn mark_fixed(self) -> Result<Self, FindingError>;
}
```

```rust
// crates/factory-core/src/domain/finding/errors.rs
pub enum FindingError {
    // … existing variants …
    /// Code `recorded-as-to-fix`; carries the status refused.
    RecordedAsToFix(FindingStatus),
    /// Code `plan-not-allowed`, like PlanNotAllowed.
    AmendNotAllowed(Phase),
}
```

```ts
// apps/desktop/src/api/factory.ts
export type Decision = "fix" | "leave" | "plan" | "amend";
export type FindingStatus = "fixed" | "needs-decision" | "to-fix" | "to-amend" | "plan-gap" | "left" | "unknown";
```

## Call Stack

Deciding amend:

- `factory answer t F2=amend` → `Command::Answer { decisions: [FindingDecision { finding: "F2", decision: "amend" }] }` → `Decision::parse("amend")` → `TaskAnswerer::answer(slug, [], [(F2, Amend)], comment)`
  - `decided` → `Finding::ensure_phase(phase)` → `Finding::ensure_decidable(Amend, phase)` (refused in revise/review with `AmendNotAllowed`) → `Finding::decide(Amend)` → `ToAmend`
  - nothing left undecided → `Task::answer(note, comment, now)`: resumes in verification (no phase move)
  - `FindingRepository::save(F2)`, `TaskRepository::save(task)`

Applying the amend (next verification round, agent per `prompts/verify.md`):

- `factory finding list t --json` shows F2 `to-amend` → agent edits the plan files and commits, adding `Decided in verification: …` to `## Review`
- `factory finding fixed t F2` → `FindingFixer::mark_fixed(slug, [F2])` → `Finding::mark_fixed()` → `Fixed`
- `factory gate t` → `GateChecker::findings_settled` (`is_open` false for all) → pass → `factory report t done` → publishing

## Test Plan

### 1. Through the entry point

Deciding amend (`crates/factory-core/src/api/tests/answer.rs`):
- `it_should_amend_a_finding_and_resume_verification`: a task blocked in verification with F1 needs-decision, `F1=amend` → F1 `to-amend`, task resumes in verification (history `answered`, note `F1=amend`), no phase move.
- `it_should_overrule_a_left_finding_with_amend`: not blocked, F1 left, `F1=amend` → F1 `to-amend`, history `decided`, still in verification.
- `it_should_fail_to_decide_amend_on_a_finding_in_revise`: task blocked in revise, `F3=amend` → `plan-not-allowed`, F3 and task unchanged.
- `it_should_fail_to_decide_amend_on_a_finding_already_to_amend`: `nothing-to-decide`.
- `it_should_fail_to_answer_with_an_unknown_decision` (existing, updated): message lists `fix, leave, plan, amend`.
- `it_should_refuse_an_empty_answer_with_decisions_pending_while_findings_wait` (existing, updated): hint lists `amend`.

Hints list amend (`crates/factory-cli/src/cli/finding_list.rs`, `crates/factory-cli/src/cli/status.rs`):
- `it_should_print_the_findings_and_how_to_decide_them` (existing, updated): the `decide:` line reads `F3=<fix|leave|plan|amend>`.
- `it_should_say_to_decide_if_findings_wait_for_a_decision` (existing, updated): the next step lists `amend`.

Applying the amend (`crates/factory-core/src/api/tests/finding.rs`, `api/tests/gate.rs`, `api/tests/advance.rs`):
- `it_should_mark_an_amended_finding_as_fixed`: F1 `to-amend`, `finding fixed F1` → `fixed`.
- `it_should_fail_to_record_a_finding_as_to_amend`: `--status to-amend` → `recorded-as-to-fix`, nothing recorded.
- `it_should_fail_the_verification_gate_while_a_plan_waits_to_be_amended`: F2 `to-amend` → `findings settled` fails `open: F2 (to-amend)`.
- `it_should_move_to_publishing_once_the_amended_finding_is_fixed`: verification with F1 fixed after an amend, report done + advance → publishing, no `plan-gap` history entry.

Instructions (`crates/factory-core/src/api/tests/instructions.rs`):
- `it_should_tell_verification_to_amend_the_plan_for_a_to_amend_finding`: the verification instructions name `to-amend`, `Decided in verification` and `factory finding fixed`, and no longer contain "Never edit the plan".
- `it_should_let_building_correct_the_plan_as_the_playbook_says`: the building instructions name `Decided while building` and no longer contain "Never rewrite the plan to fit the code".

Findings panel (`apps/desktop/src/task/FindingsPanel.test.tsx`; the last test in `apps/desktop/src/api/fake-factory.test.ts`, as the contract suite seeds no findings):
- `should offer amend plan and preselect it when recommended`.
- `should send an amend and resume verification`: the request body carries `F2: "amend"`; the notice is "Decisions sent. An agent resumed verification.".
- `should send the task back to planning if the plan must change` (existing, updated to the plan-again label).
- `should show a finding to amend as settled with its own status`.
- `should keep a task in verification and fix the plan if a finding is decided amend`: answer `{ F2: "amend" }` → the finding is `to-amend`, the task resumes in verification; once its agent runs, the finding is `fixed` and the task moves to publishing.

### 3. Below the entry point

- `decision.rs`: `it_should_parse_every_decision` and `it_should_fail_if_decision_is_unknown` (updated) — supports "Deciding amend".
- `finding_status.rs`: `it_should_parse_every_status` and `it_should_fail_if_status_is_unknown` (updated) — supports "Applying the amend".
- `errors.rs`: `it_should_give_every_finding_error_its_own_code` keeps passing with `AmendNotAllowed` mapped to `plan-not-allowed` (listed outside the uniqueness set, as the existing `PlanNotAllowed` is).

### 4. End to end

- `e2e-tests/tests/findings.spec.js`: `a finding decided as "amend plan" amends the plan and the task goes on to publishing` — decide "Amend plan" on the board, the fake agent commits a plan edit and marks the finding fixed, the pull request opens and the Findings document shows the finding "Fixed". The fake agent's `verify` script (`e2e-tests/fakes/agent.mjs`) learns `to-amend`.
- `a finding decided as "change the plan" sends the task back to planning` (existing): updated to the plan-again label.
