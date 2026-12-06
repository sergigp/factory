## Review

- Review is watched by the server's scheduler pass (per task at most every `[review] poll_secs`, default 60) and on `factory run <task>`, not a `factory watch` command or webhooks: one driver, already periodic, and `factory serve`/`run` drive the whole loop alone.
- `published` becomes `review` (serde alias), and `review`/`merging` wait on a new `waits_on` value `pull-request`, not `nobody`; a human-route task waiting for approval waits on `human`.
- Approval (Q1): a GitHub `APPROVED` review of the head commit by a non-bot, or a non-bot `/approve` comment after the head commit and after the task entered review; `factory approve` posts that comment, not a factory-only approval record.
- Factory replies (Q2): `factory comment … --reply` posts and remembers the reply's id; `reply` is a port write that returns the posted id (the one way to know it), like the atomic-number deviation.
- Behind only (Q3): the factory rebases and force-pushes with lease itself, no agent and no round; only conflicts or a failed rebase become reason `rebase`.
- Route `auto` by hand (Q5): only when no hard rule and the complexity is within `auto_merge`; a person's `human` is always accepted. Desktop in full (Q4): route section with buttons, approve, comments panel.
- Revision after verification: the route is decided again when the head, the reported risks, the needs-decision findings or the `finding` outcomes change (F1), not on every watch (human checks are costly commands); bad `human_paths` globs fail the config read (F2), not dropped; approval is each person's latest `APPROVED`/`CHANGES_REQUESTED` review or valid `/approve`, none while a change request on the head stands (F3); an approving review's body is not a comment (F6); a never-reset `revise_round` numbers rounds and stamps comments, beside the cap count `revise_rounds` (F10), not a filter on answered comments (an outcome may be replaced in its round).
- New types: `Complexity`, `RiskReport`, `ReportedRisk`, `Route`, `RouteKind`, `RouteReason`, `RouteEvidence`, `ReviseReason`, `ReviewWait`, `ReviewVerdict`, `PullRequestReview`, `Mergeability`, `ChecksState`, `ReviewDecision`, `ReviewDecisionKind` (replace `Approval`), `MergeMethod`, `AutoMerge`, `HumanPath`, `ReviewConfig`, `MergingConfig`, aggregate `review_comment` (`ReviewComment`, `CommentId`, …); services `PullRequestWatcher`, `RouteDecider`, `CommentRecorder`, `CommentFinder`, `RouteSetter`, `TaskApprover`; port `CommentRepository`; `PullRequestRepository` and `WorktreeRepository` gain methods.
- Storage: `task.json` gains `route` (its `basis` with `decided_findings`, `revised_findings`), `reported_risks`, `revise_rounds`, `revise_round`, `revise_reasons`, `waiting_for`, `follow_up_of` (serde defaults); new `tasks/<slug>/comments.json`; findings gain `asked_human` (default false). CLI: `comment`, `comments`, `route`, `approve`, `report` risk flags. HTTP: `GET/POST …/comments[/{id}]`, `POST …/route`, `POST …/approve`.
- `glob` (already in `Cargo.lock`) for `human_paths`, not `globset` (pulls regex and aho-corasick).
- Assumptions: `auto_merge` defaults to `never`; `max_rounds` 3; revise needs a playbook for readiness (breaking for existing configs); a paused scheduler still watches and merges; review summaries count only with a body or changes requested; a failed label is a watch failure (retried next watch); bots' reviews neither approve nor block a human route (their change requests still send it to revise as comments); `revise_round` defaults to 0 on read (no task was in revise before this change); no contract test against real GitHub (fake `gh` fixtures; real repo is a manual check).
- Out of scope: webhooks, resolving threads by the factory, per-comment GitHub reactions, re-running flaky CI. Divergences for the playbooks: `revise-round.md` steps 7–8 merge into `factory comment --reply`; `rebase` reason only for conflicts.
- Risks: a factory rebase push invalidates human approvals of every open PR when `main` moves; polling costs ~5 `gh` calls per task per minute; an agent with `gh` could post `/approve` (mitigated: only comments after the task last entered review count).
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Task phases after the change
---
stateDiagram-v2
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  verification --> publishing: done
  publishing --> review: done + gate
  review --> revise: comments / rebase / ci
  revise --> review: done + gate
  review --> review: rebased (behind only)
  review --> merging: ready for the route
  merging --> closed: merged + cleanup
  merging --> review: merge postponed / merge failed (blocked)
  review --> closed: merged outside / PR closed
  merging --> closed: PR closed outside
  class review,revise,merging new
  class publishing,closed changed
```

```mermaid
---
title: New and changed types
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  class Task:::changed
  class Report:::changed
  class Route:::new
  class RouteEvidence:::new
  class RiskReport:::new
  class ReviewComment:::new
  class PullRequestReview:::new
  class ReviewVerdict:::new
  class PullRequestWatcher:::new
  class RouteDecider:::new
  class PullRequestRepository:::changed
  class CommentRepository:::new
  Task --> Route
  Task --> "*" ReportedRisk
  Report --> RiskReport
  PullRequestReview --> "*" ReviewComment
  ReviewVerdict ..> PullRequestReview
  PullRequestWatcher --> PullRequestRepository
  PullRequestWatcher --> CommentRepository
  PullRequestWatcher --> RouteDecider
  RouteDecider ..> RouteEvidence
  Route ..> RouteEvidence
```

```mermaid
---
title: One watch of a task in review
---
sequenceDiagram
  box rgb(212,245,212) New
    participant W as PullRequestWatcher
    participant D as RouteDecider
    participant C as CommentRepository
  end
  box rgb(255,241,194) Changed
    participant S as Scheduler
    participant G as PullRequestRepository
    participant T as TaskRepository
  end
  S->>W: watch(slug)
  W->>G: find_review(slug)
  W->>C: insert(slug, new comment) per unseen comment
  alt merged or closed outside
    W->>T: save(task.merged_outside(now) / pull_request_closed(now))
  else open
    W->>D: basis(task, review), then decide(task, review) when the basis differs
    W->>G: label(pr, route.kind) when labels differ
    alt verdict Revise(reasons)
      W->>C: save(slug, comment.handed_to(round))
      W->>T: save(task.send_to_revise(reasons, max_rounds, now))
    else verdict Behind
      W->>W: rebase + push, or Revise([rebase])
    else verdict Ready
      W->>T: save(task.start_merging(note, now))
      W->>G: find_review(slug), merge(pr, method)
      alt gh refuses
        W->>T: save(task.fail_merge(error, now))
      end
    else verdict Waiting(wait)
      W->>T: save(task.await_review(wait)) when changed
    end
  end
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/phase.rs
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Backlog, Planning,
    #[serde(alias = "ready-for-development")] ReadyToBuild,
    Building, Verification, Publishing,
    #[serde(alias = "published")] Review,
    Revise, Merging, Closed, Cancelled,
}
impl Phase {
    pub const ALL: [Phase; 11];
    pub fn after(self, outcome: Outcome) -> Option<Phase>; // + Publishing/Revise + Done -> Review
    pub fn round_cap(self) -> Option<u32>;                 // + Revise -> 2
    pub fn accepts_needs_human(self) -> bool;              // + Revise
    pub fn has_playbook(self) -> bool;                     // + Revise
    pub fn reports_risk(self) -> bool;                     // Publishing | Revise
    pub fn watches_pull_request(self) -> bool;             // Review | Merging
}
```

```rust
// crates/factory-core/src/domain/task/complexity.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Complexity { Low, Medium, High }
impl Complexity {
    pub const ALL: [Complexity; 3];
    pub fn parse(value: &str) -> Result<Self, ValidationError>;
    pub fn as_str(self) -> &'static str;
}

// crates/factory-core/src/domain/task/risk_report.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskReport {
    pub complexity: Complexity,
    pub reason: String,
    pub deploy_steps: bool,
    pub manual_rollback: bool,
}
impl RiskReport {
    /// None when no flag is given; fails on a blank reason or flags without --complexity.
    pub fn from_flags(complexity: Option<String>, reason: Option<String>, deploy_steps: bool, manual_rollback: bool) -> Result<Option<Self>, ValidationError>;
}

// crates/factory-core/src/domain/task/reported_risk.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportedRisk { pub at: DateTime<Utc>, pub phase: Phase, pub risk: RiskReport }

// crates/factory-core/src/domain/task/report.rs
pub struct Report {
    pub outcome: Outcome,
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<RiskReport>,
}
```

```rust
// crates/factory-core/src/domain/task/revise_reason.rs
#[serde(rename_all = "kebab-case")]
pub enum ReviseReason { Rebase, Ci, Comments }
impl ReviseReason { pub fn as_str(self) -> &'static str; }

// crates/factory-core/src/domain/task/review_wait.rs
#[serde(rename_all = "kebab-case")]
pub enum ReviewWait { Checks, Mergeability, Approval }
impl ReviewWait { pub fn as_str(self) -> &'static str; }

// crates/factory-core/src/domain/task/route_kind.rs
#[serde(rename_all = "kebab-case")]
pub enum RouteKind { Auto, Human }
impl RouteKind {
    pub fn parse(value: &str) -> Result<Self, ValidationError>; // "unknown route '<v>'; expected one of: auto, human"
    pub fn as_str(self) -> &'static str;
    pub fn label(self) -> &'static str; // "route:auto" | "route:human"
}

// crates/factory-core/src/domain/task/route_reason.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "kebab-case")]
pub enum RouteReason {
    NoComplexity,
    AutoMergeNever,
    AboveLimit { complexity: Complexity, limit: AutoMerge },
    HumanPath { file: String, glob: String },
    DeploySteps,
    ManualRollback,
    FindingDecided { finding: FindingId },
    RevisedFinding { finding: FindingId, severity: Severity },
    HumanCheckFailed { check: String },
    ForcedByPerson { reason: Option<String> },
}
impl fmt::Display for RouteReason { /* texts of the spec's "Merge route" */ }

// crates/factory-core/src/domain/task/route_evidence.rs
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RouteEvidence {
    pub highest_complexity: Option<Complexity>,
    pub last_risk: Option<RiskReport>,
    pub human_paths: Vec<(String, String)>,             // (file, glob)
    pub decided_findings: Vec<FindingId>,
    pub revised_findings: Vec<(FindingId, Severity)>,
    pub failed_human_checks: Vec<String>,
    pub basis: RouteBasis,
}

// crates/factory-core/src/domain/task/route.rs
/// What a route was decided on; a watch decides again when any field differs (F1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RouteBasis {
    pub head: String,
    pub reports: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub decided_findings: Vec<FindingId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub revised_findings: Vec<(FindingId, Severity)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub kind: RouteKind,
    pub reasons: Vec<RouteReason>,
    pub set_by_person: bool,
    pub basis: RouteBasis,
}
impl Route {
    /// The route from the evidence; a human previous route stays human with its reasons, unless a person set it auto.
    pub fn decide(previous: Option<&Route>, evidence: &RouteEvidence, limit: AutoMerge) -> Route;
    pub fn forced_human(previous: Option<&Route>, reason: Option<String>, basis: RouteBasis) -> Route;
    /// Err with the reasons that keep it human.
    pub fn set_auto(evidence: &RouteEvidence, limit: AutoMerge) -> Result<Route, Vec<RouteReason>>;
    pub fn is_decided_on(&self, basis: &RouteBasis) -> bool;
}
```

```rust
// crates/factory-core/src/domain/task/task.rs
pub struct Task {
    // … existing fields …
    #[serde(default, skip_serializing_if = "Option::is_none")] pub route: Option<Route>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub reported_risks: Vec<ReportedRisk>,
    #[serde(default)] pub revise_rounds: u32,   // counted by the review cap; reset by an answer
    #[serde(default)] pub revise_round: u32,    // number of the last revise round; never reset (F10)
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub revise_reasons: Vec<ReviseReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub waiting_for: Option<ReviewWait>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub follow_up_of: Option<TaskSlug>,
}
impl Task {
    pub fn report(self, outcome: Outcome, note: Option<String>, risk: Option<RiskReport>, now: DateTime<Utc>) -> Result<Self, TaskError>;
    // advance(): stores report.risk as a ReportedRisk; Publishing -> Review resets revise_rounds
    pub fn send_to_revise(self, reasons: Vec<ReviseReason>, max_rounds: u32, now: DateTime<Utc>) -> Self; // blocks at the cap; else revise_rounds + 1, revise_round + 1
    pub fn rebased(self, base_branch: &str, now: DateTime<Utc>) -> Self;
    pub fn with_route(self, route: Route, now: DateTime<Utc>) -> Self;     // history only when kind/reasons change
    pub fn await_review(self, wait: Option<ReviewWait>) -> Self;          // no history, no updated_at
    pub fn start_merging(self, note: String, now: DateTime<Utc>) -> Result<Self, TaskError>;
    pub fn postpone_merge(self, why: String, now: DateTime<Utc>) -> Self;
    pub fn fail_merge(self, error: String, now: DateTime<Utc>) -> Self;
    pub fn merged(self, method: MergeMethod, now: DateTime<Utc>) -> Self;
    pub fn merged_outside(self, now: DateTime<Utc>) -> Self;
    pub fn pull_request_closed(self, now: DateTime<Utc>) -> Self;
    pub fn block_cleanup(self, reason: String, now: DateTime<Utc>) -> Self;
    pub fn comment_answered(self, id: &CommentId, outcome: CommentOutcomeKind, note: String, follow_up: Option<&TaskSlug>, now: DateTime<Utc>) -> Self;
    pub fn as_follow_up_of(self, parent: TaskSlug) -> Self;
    pub fn highest_complexity(&self) -> Option<Complexity>;
    pub fn entered_review_at(&self) -> Option<DateTime<Utc>>;
    pub fn waits_on_pull_request(&self) -> bool;
    pub fn ensure_runnable(&self) -> Result<(), TaskError>; // agent or pull-request
    // close(): from Review | Merging; answer(): resets revise_rounds in Review; waits_on(): + "pull-request"
}

// crates/factory-core/src/domain/task/errors.rs
pub enum TaskError {
    // … existing …
    #[error("complexity is reported only with done in publishing or revise; the task is in {0}")]
    RiskNotReportable(Phase),                 // risk-not-reportable
    #[error("the route stays human: {0}")]
    HumanRouteRequired(String),               // human-route-required
}
```

```rust
// crates/factory-core/src/domain/review_comment/comment_id.rs
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CommentId(String);
impl CommentId {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError>; // r|c|v + digits
    pub fn kind(&self) -> CommentKind;
    pub fn number(&self) -> u64;
}

// crates/factory-core/src/domain/review_comment/comment_kind.rs
pub enum CommentKind { Inline, Conversation, Review }

// crates/factory-core/src/domain/review_comment/comment_author.rs
pub struct CommentAuthor { pub login: String, pub bot: bool }

// crates/factory-core/src/domain/review_comment/comment_outcome_kind.rs
#[serde(rename_all = "kebab-case")]
pub enum CommentOutcomeKind { Done, Question, FollowUp, Finding }
impl CommentOutcomeKind { pub fn parse(value: &str) -> Result<Self, ValidationError>; pub fn as_str(self) -> &'static str; }

// crates/factory-core/src/domain/review_comment/comment_outcome.rs
pub struct CommentOutcome {
    pub kind: CommentOutcomeKind,
    pub note: String,
    pub finding: Option<FindingId>,
    pub question: Option<QuestionId>,
    pub follow_up: Option<TaskSlug>,
    pub reply: Option<CommentId>,
    pub at: DateTime<Utc>,
}

// crates/factory-core/src/domain/review_comment/comment_outcome_draft.rs
pub struct CommentOutcomeDraft {
    pub comment: CommentId,
    pub kind: CommentOutcomeKind,
    pub note: String,
    pub reply: Option<String>,
    pub finding: Option<FindingId>,
    pub question: Option<QuestionId>,
}

// crates/factory-core/src/domain/review_comment/review_comment.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: CommentId,
    pub author: CommentAuthor,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub body: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)] pub from_factory: bool,
    #[serde(default)] pub round: Option<u32>,
    #[serde(default)] pub outcome: Option<CommentOutcome>,
}
impl ReviewComment {
    pub fn posted_by_factory(id: CommentId, author: CommentAuthor, body: String, created_at: DateTime<Utc>) -> Self;
    pub fn waits(&self) -> bool;                 // !from_factory && outcome.is_none() && !is_approval()
    pub fn is_approval(&self) -> bool;           // first line, trimmed, is "/approve"
    pub fn handed_to(self, round: u32) -> Self;
    pub fn answered(self, outcome: CommentOutcome) -> Self;
    /// The observed comments not stored yet, in the order observed.
    pub fn unseen(stored: &[ReviewComment], observed: &[ReviewComment]) -> Vec<ReviewComment>;
}

// crates/factory-core/src/domain/review_comment/errors.rs
pub enum CommentError {
    #[error("comment '{0}' not found")] NotFound(CommentId),                       // comment-not-found
    #[error("a question outcome needs --question <id>")] MissingQuestion,         // invalid-input
    #[error("a finding outcome needs --finding <id>")] MissingFinding,            // invalid-input
    #[error(transparent)] Validation(#[from] ValidationError),
    #[error(transparent)] Question(#[from] QuestionError),
    #[error(transparent)] Finding(#[from] FindingError),
    #[error(transparent)] Task(#[from] TaskError),
    #[error(transparent)] Infrastructure(#[from] anyhow::Error),
}
```

```rust
// crates/factory-core/src/domain/pull_request/pull_request.rs
pub struct PullRequest { pub url: String, pub state: PullRequestState, pub head: String }

// crates/factory-core/src/domain/pull_request/mergeability.rs
pub enum Mergeability { Mergeable, Conflicting, Unknown }

// crates/factory-core/src/domain/pull_request/checks_state.rs
pub enum ChecksState { Passed, Pending, Failed(Vec<String>) }

// crates/factory-core/src/domain/pull_request/review_decision.rs   (replaces approval.rs, F3)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDecision { pub author: CommentAuthor, pub kind: ReviewDecisionKind, pub commit: String, pub at: DateTime<Utc> }

// crates/factory-core/src/domain/pull_request/review_decision_kind.rs
/// A submitted review's state that decides: COMMENTED, DISMISSED and PENDING reviews are no decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewDecisionKind { Approved, ChangesRequested }

// crates/factory-core/src/domain/pull_request/merge_method.rs
#[serde(rename_all = "kebab-case")]
pub enum MergeMethod { Squash, Merge, Rebase }
impl MergeMethod { pub const PREFERRED: [MergeMethod; 3]; pub fn parse(value: &str) -> Result<Self, ValidationError>; pub fn as_str(self) -> &'static str; }

// crates/factory-core/src/domain/pull_request/pull_request_review.rs
pub struct PullRequestReview {
    pub pull_request: PullRequest,
    pub head_committed_at: DateTime<Utc>,
    pub mergeability: Mergeability,
    pub behind_base: u32,
    pub checks: ChecksState,
    pub files: Vec<String>,
    pub labels: Vec<String>,
    pub decisions: Vec<ReviewDecision>,  // every APPROVED / CHANGES_REQUESTED review, oldest first (was `approvals`)
    pub comments: Vec<ReviewComment>, // observed: no outcome, round or from_factory; no APPROVED summary (F6)
}

// crates/factory-core/src/domain/pull_request/review_verdict.rs
pub enum ReviewVerdict {
    Merged,
    Closed,
    Revise(Vec<ReviseReason>),
    Behind,
    Ready { approved_by: Option<String> },
    Waiting(ReviewWait),
}
impl ReviewVerdict {
    /// Pure: what the watch does with a task in review. `comments` are the stored ones, merged with the observed.
    pub fn of(task: &Task, review: &PullRequestReview, comments: &[ReviewComment]) -> ReviewVerdict;
}
```

```rust
// crates/factory-core/src/domain/config/auto_merge.rs
#[serde(rename_all = "kebab-case")]
pub enum AutoMerge { Never, Low, Medium, High }
impl AutoMerge { pub fn allows(self, complexity: Complexity) -> bool; pub fn as_str(self) -> &'static str; }

// crates/factory-core/src/domain/config/human_path.rs   (F2)
/// A valid `human_paths` glob; serde reads it through `new`, so a bad glob fails the config read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct HumanPath { glob: String, pattern: glob::Pattern }
impl HumanPath {
    /// Err `invalid human_paths glob '<glob>': <glob's error>`.
    pub fn new(glob: impl Into<String>) -> Result<Self, ValidationError>;
    pub fn as_str(&self) -> &str;
    pub fn matches(&self, file: &str) -> bool; // require_literal_separator
}

// crates/factory-core/src/domain/config/review_config.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewConfig {
    #[serde(default)] pub auto_merge: AutoMerge,                     // Never
    #[serde(default)] pub human_paths: Vec<HumanPath>,               // was Vec<String>; ConfigView keeps strings
    #[serde(default)] pub human_checks: IndexMap<String, String>,
    #[serde(default)] pub bots: Vec<String>,
    #[serde(default = "default_max_rounds")] pub max_rounds: u32,   // 3
    #[serde(default = "default_poll_secs")] pub poll_secs: u64,     // 60
}
impl ReviewConfig {
    pub fn human_checks_for(&self, slug: &TaskSlug) -> Vec<Check>;
    pub fn touched_human_paths(&self, files: &[String]) -> Vec<(String, String)>; // glob::Pattern, require_literal_separator
}

// crates/factory-core/src/domain/config/merging_config.rs
pub struct MergingConfig { #[serde(default)] pub method: Option<MergeMethod> }

// crates/factory-core/src/domain/config/factory_config.rs
pub struct FactoryConfig {
    // … existing …
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")] pub revise: PhaseConfig,
    #[serde(default)] pub review: ReviewConfig,
    #[serde(default)] pub merging: MergingConfig,
}
// checks_for: Building | Verification | Revise get build/test/lint; phase_config: + Revise
```

```rust
// crates/factory-core/src/domain/finding/finding.rs
pub struct Finding {
    // … existing …
    #[serde(default)] pub asked_human: bool,
}
impl Finding {
    pub fn ensure_phase(phase: Phase) -> Result<(), FindingError>;                  // Verification | Revise
    pub fn ensure_decidable(decision: Decision, phase: Phase) -> Result<(), FindingError>; // no Plan in Review/Revise
}
// crates/factory-core/src/domain/finding/errors.rs
pub enum FindingError { /* … */ #[error("a task in {0} cannot go back to planning; decide fix or leave, or record a follow-up")] PlanNotAllowed(Phase) } // plan-not-allowed
```

```rust
// crates/factory-core/src/infrastructure/repositories/github_pull_request_repository.rs
pub trait PullRequestRepository: Send + Sync {
    fn check(&self) -> anyhow::Result<()>;
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>>;   // + head (headRefOid)
    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()>;
    /// `gh pr view --json …` + `gh api` for compare, reviews, pulls/comments, issues/comments.
    fn find_review(&self, slug: &TaskSlug, bots: &[String]) -> anyhow::Result<Option<PullRequestReview>>;
    fn find_merge_method(&self) -> anyhow::Result<Option<MergeMethod>>;
    /// `gh pr merge <url> --<method> --match-head-commit <head>`.
    fn merge(&self, pull_request: &PullRequest, method: MergeMethod) -> anyhow::Result<()>;
    /// Creates the label if missing (`gh label create --force`), adds it, removes the other route label.
    fn label(&self, pull_request: &PullRequest, route: RouteKind) -> anyhow::Result<()>;
    /// Posts `body` in `to`'s thread; returns the posted comment's id.
    fn reply(&self, pull_request: &PullRequest, to: &ReviewComment, body: &str) -> anyhow::Result<CommentId>;
    fn comment(&self, pull_request: &PullRequest, body: &str) -> anyhow::Result<()>;
}
// FakePullRequestRepository: with_review(slug, PullRequestReview), failing_merge(problem), failing_reply(problem),
//   merges(), labels(), replies(), comments() for asserts.

// crates/factory-core/src/infrastructure/repositories/git_worktree_repository.rs
pub trait WorktreeRepository: Send + Sync {
    // … existing …
    /// fetch origin <base>, rebase onto origin/<base>; aborts and fails on conflict; fails on uncommitted files.
    fn rebase(&self, worktree: &Worktree) -> anyhow::Result<()>;
    /// git push --force-with-lease origin <slug>.
    fn push(&self, worktree: &Worktree) -> anyhow::Result<()>;
}

// crates/factory-core/src/infrastructure/repositories/file_comment_repository.rs
pub trait CommentRepository: Send + Sync {
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<ReviewComment>>;  // oldest first
    fn insert(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()>;
    fn save(&self, slug: &TaskSlug, comment: &ReviewComment) -> anyhow::Result<()>;
}
pub struct FileCommentRepository { paths: FactoryPaths }               // tasks/<slug>/comments.json
impl FileCommentRepository { pub fn new(paths: FactoryPaths) -> Self; }
```

```rust
// crates/factory-core/src/domain/services/route_decider.rs
pub struct RouteDecider { configs: Arc<dyn ConfigRepository>, findings: Arc<dyn FindingRepository>, comments: Arc<dyn CommentRepository>, checks: Arc<dyn CheckRunner>, paths: FactoryPaths }
impl RouteDecider { pub fn new(configs: Arc<dyn ConfigRepository>, findings: Arc<dyn FindingRepository>, comments: Arc<dyn CommentRepository>, checks: Arc<dyn CheckRunner>, paths: FactoryPaths) -> Self; }
pub trait RouteDeciderApi: Send + Sync {
    /// Gathers the evidence (findings, comment outcomes, human paths, human checks) and decides.
    fn decide(&self, task: &Task, review: &PullRequestReview) -> Result<Route, TaskError>;
    /// The cheap part of the evidence (head, report count, needs-decision findings, finding outcomes), without running human checks (F1).
    fn basis(&self, task: &Task, review: &PullRequestReview) -> Result<RouteBasis, TaskError>;
    fn set_auto(&self, task: &Task, review: Option<&PullRequestReview>) -> Result<Route, TaskError>;
}

// crates/factory-core/src/domain/services/pull_request_watcher.rs
pub struct PullRequestWatcher { finder: TaskFinder, tasks: Arc<dyn TaskRepository>, configs: Arc<dyn ConfigRepository>, pull_requests: Arc<dyn PullRequestRepository>, worktrees: Arc<dyn WorktreeRepository>, comments: Arc<dyn CommentRepository>, decider: RouteDecider, closer: TaskCloser, locks: TaskLocks, clock: Arc<dyn Clock> }
impl PullRequestWatcher { pub fn new(/* the fields above, finder built from tasks */) -> Self; }
pub trait PullRequestWatcherApi: Send + Sync {
    /// Reads the pull request of a task in review or merging and acts on it; returns the task as saved.
    fn watch(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

// crates/factory-core/src/domain/services/task_closer.rs
pub trait TaskCloserApi: Send + Sync {
    fn close(&self, slug: &TaskSlug) -> Result<Task, TaskError>;       // from Review | Merging
    /// Removes the worktree and branch of a task whose pull request is done; WorkWouldBeLost on uncommitted files.
    fn clean_up(&self, task: &Task) -> Result<(), TaskError>;
}

// crates/factory-core/src/domain/services/comment_recorder.rs
pub struct CommentRecorder { finder: TaskFinder, tasks: Arc<dyn TaskRepository>, comments: Arc<dyn CommentRepository>, questions: Arc<dyn QuestionRepository>, findings: Arc<dyn FindingRepository>, pull_requests: Arc<dyn PullRequestRepository>, creator: TaskCreator, clock: Arc<dyn Clock> }
pub trait CommentRecorderApi: Send + Sync {
    fn record(&self, slug: &TaskSlug, draft: CommentOutcomeDraft) -> Result<ReviewComment, CommentError>;
}

// crates/factory-core/src/domain/services/comment_finder.rs
pub trait CommentFinderApi: Send + Sync {
    /// Without the factory's own replies, oldest first.
    fn list(&self, slug: &TaskSlug) -> Result<Vec<ReviewComment>, TaskError>;
}

// crates/factory-core/src/domain/services/route_setter.rs
pub trait RouteSetterApi: Send + Sync {
    fn set(&self, slug: &TaskSlug, kind: RouteKind, reason: Option<String>) -> Result<Task, TaskError>;
}

// crates/factory-core/src/domain/services/task_approver.rs
pub trait TaskApproverApi: Send + Sync {
    /// Posts `/approve` on the pull request of a task in review.
    fn approve(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

// crates/factory-core/src/domain/services/task_runner.rs
pub struct TaskRunner { /* … */ watcher: PullRequestWatcher }
// drive(): loops while waits_on_agent() || waits_on_pull_request(); a watch that leaves it waiting on its PR ends the run.

// crates/factory-core/src/domain/services/outcome_reporter.rs
pub trait OutcomeReporterApi: Send + Sync {
    fn report(&self, slug: &TaskSlug, outcome: Outcome, note: Option<String>, risk: Option<RiskReport>) -> Result<Task, TaskError>;
}

// crates/factory-core/src/domain/services/gate_checker.rs
const WORK_PUSHED: &str = "work pushed";
const COMMENTS_ANSWERED: &str = "comments answered";
pub struct GateChecker { /* … */ comments: Arc<dyn CommentRepository> }

// crates/factory-core/src/domain/services/phase_instructions.rs
const REVISE_SKILL: &str = include_str!("../../../../../skills/factory-revise/SKILL.md");
pub struct PhaseInstructions { finder: TaskFinder, comments: Arc<dyn CommentRepository> }
```

```rust
// crates/factory-core/src/api/command.rs
pub enum Command {
    // … existing …
    Report { task: String, outcome: String, reason: Option<String>, risk: RiskInput },
    Watch { task: String },
    Comment { task: String, comment: String, outcome: CommentOutcomeInput },
    Route { task: String, route: String, reason: Option<String> },
    Approve { task: String },
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskInput { pub complexity: Option<String>, pub complexity_reason: Option<String>, pub deploy_steps: bool, pub manual_rollback: bool }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentOutcomeInput { pub outcome: String, pub note: String, pub reply: Option<String>, pub finding: Option<String>, pub question: Option<String> }

// crates/factory-core/src/api/query.rs
pub enum Query { /* … */ Comments { task: String } }

// crates/factory-core/src/api/reply.rs
pub enum Reply { /* … */ Comment(CommentView), Comments(CommentListView) }

// crates/factory-core/src/views/comment_view.rs
pub struct CommentView { pub id: String, pub kind: String, pub author: String, pub bot: bool, pub path: Option<String>, pub line: Option<u32>, pub body: String, pub created_at: String, pub round: Option<u32>, pub outcome: Option<CommentOutcomeView> }
pub struct CommentOutcomeView { pub kind: String, pub note: String, pub finding: Option<String>, pub question: Option<String>, pub follow_up: Option<String>, pub reply: Option<String> }
pub struct CommentListView { pub slug: String, pub waiting: usize, pub comments: Vec<CommentView> }

// crates/factory-core/src/views/route_view.rs
pub struct RouteView { pub kind: String, pub reasons: Vec<String>, pub set_by_person: bool }

// crates/factory-core/src/views/task_view.rs
pub struct TaskView { /* … */ pub route: Option<RouteView>, pub complexity: Option<String>, pub revise_rounds: u32, pub review_round_cap: Option<u32>, pub revise_reasons: Vec<String>, pub waiting_for: Option<String>, pub comments_waiting: usize, pub follow_up_of: Option<String> }

// crates/factory-core/src/views/config_view.rs
pub struct ConfigView { /* … */ pub revise_playbook: Option<String>, pub revise_checks: IndexMap<String, String>, pub auto_merge: String, pub human_paths: Vec<String>, pub human_checks: IndexMap<String, String>, pub bots: Vec<String>, pub max_rounds: u32, pub poll_secs: u64, pub merge_method: Option<String> }
```

```rust
// crates/factory-server/src/http/dto.rs
pub struct ReportRequest { pub outcome: String, #[serde(default)] pub reason: Option<String>, #[serde(default)] pub complexity: Option<String>, #[serde(default)] pub complexity_reason: Option<String>, #[serde(default)] pub deploy_steps: bool, #[serde(default)] pub manual_rollback: bool }
pub struct RouteRequest { pub route: String, #[serde(default)] pub reason: Option<String> }
pub struct CommentOutcomeRequest { pub outcome: String, pub note: String, #[serde(default)] pub reply: Option<String>, #[serde(default)] pub finding: Option<String>, #[serde(default)] pub question: Option<String> }

// crates/factory-server/src/http/tasks.rs
pub async fn comments(State(factory): State<Factory>, Path((project, task)): Path<(String, String)>, Query(query): Query<RequestQuery>) -> Result<Json<CommentListView>, HttpError>;
pub async fn record_comment(State(factory): State<Factory>, Path((project, task, comment)): Path<(String, String, String)>, Query(query): Query<RequestQuery>, body: Bytes) -> Result<Json<CommentView>, HttpError>;
// command(): + "route" (RouteRequest), "approve"; "report" carries RiskInput

// crates/factory-server/src/scheduler/mod.rs
struct State { /* … */ watched: HashMap<TaskKey, DateTime<Utc>> }
impl Scheduler {
    /// Watches every due task in review or merging, one at a time; called by the server loop after `schedule`.
    pub fn watch_pull_requests(&self);
}
```

```rust
// crates/factory-cli/src/cli/mod.rs
Report { task: String, outcome: String, #[arg(long)] reason: Option<String>, #[arg(long)] complexity: Option<String>, #[arg(long = "complexity-reason")] complexity_reason: Option<String>, #[arg(long = "deploy-steps")] deploy_steps: bool, #[arg(long = "manual-rollback")] manual_rollback: bool },
Comment { task: String, comment_id: String, outcome: String, #[arg(long)] note: String, #[arg(long)] reply: Option<String>, #[arg(long)] finding: Option<String>, #[arg(long)] question: Option<String> },
Comments { task: String },
Route { task: String, route: String, #[arg(long)] reason: Option<String> },
Approve { task: String },

// crates/factory-cli/src/cli/comment.rs
pub fn run(client: &Client, task: String, comment: String, outcome: CommentOutcomeInput) -> Result<CommentView, CliError>;
// crates/factory-cli/src/cli/comments.rs
pub fn run(client: &Client, task: String) -> Result<CommentListView, CliError>;
// crates/factory-cli/src/cli/route.rs
pub fn run(client: &Client, task: String, route: String, reason: Option<String>) -> Result<TaskView, CliError>;
// crates/factory-cli/src/cli/approve.rs
pub fn run(client: &Client, task: String) -> Result<TaskView, CliError>;
// crates/factory-cli/src/cli/report.rs
pub fn run(client: &Client, task: String, outcome: String, reason: Option<String>, risk: RiskInput) -> Result<TaskView, CliError>;
// crates/factory-cli/src/cli/run.rs: follow() goes on while waits_on is "agent" or "pull-request"
```

```ts
// apps/desktop/src/api/factory.ts
export const PHASES = ["backlog", "planning", "ready-to-build", "building", "verification", "publishing", "review", "revise", "merging", "closed"] as const;
export type Route = { readonly kind: "auto" | "human"; readonly reasons: readonly string[]; readonly set_by_person: boolean };
export type ReviewWait = "checks" | "mergeability" | "approval";
export type Task = { /* … */ readonly route?: Route; readonly complexity?: string; readonly waiting_for?: ReviewWait; readonly comments_waiting?: number; readonly follow_up_of?: string };
export type CommentOutcome = { readonly kind: "done" | "question" | "follow-up" | "finding"; readonly note: string; readonly finding?: string; readonly question?: string; readonly follow_up?: string };
export type Comment = { readonly id: string; readonly kind: "inline" | "conversation" | "review"; readonly author: string; readonly bot: boolean; readonly path?: string; readonly line?: number; readonly body: string; readonly created_at: string; readonly outcome?: CommentOutcome };
export interface Factory { /* … */ comments(project: string, slug: string): Promise<readonly Comment[]>; setRoute(project: string, slug: string, route: Route["kind"]): Promise<Task>; approve(project: string, slug: string): Promise<Task> }

// apps/desktop/src/board/task-text.ts
export type Need = /* … */ | "review" | "approve" | "merging";   // "merge" removed
export function reviewStatus(wait: ReviewWait | undefined): string;

// apps/desktop/src/task/route-text.ts
export function routeHeading(route: Route): string;                 // "Merges alone" | "Needs a person"[ (set by you)]
export function routeMove(route: Route): { label: string; to: Route["kind"] };

// apps/desktop/src/task/comment-text.ts
export function commentOutcomeText(outcome: CommentOutcome | undefined): string;

// apps/desktop/src/task/RouteSection.tsx
export function RouteSection(props: { task: Task; onSetRoute: (kind: Route["kind"]) => void; busy: boolean }): JSX.Element;
// apps/desktop/src/task/CommentsPanel.tsx
export function CommentsPanel(props: { comments: readonly Comment[]; onOpenTask: (slug: string) => void }): JSX.Element;
```

## Call Stack

**Scheduler watch pass** (server loop, after `schedule()`, on `spawn_blocking`):
`Scheduler::watch_pull_requests()` → `api.query(nowhere, ListAll)` → filter phase `review|merging`, `!agent_running`, no run held, `watched[key] + poll_secs <= now` → per task `api.execute(project, Command::Watch { task })` → `commands::watch` → `services.watcher.watch(&slug)`; on `Ok(view)` whose `updated_at` changed: `publish(Changed)` (+`publish_wait` when `waits_on == human`), `wake()` when `waits_on == agent`; on `Err`: `record_problem(project, key, message)`.

**`PullRequestWatcher::watch(slug)`** (under `locks.acquire(slug)`):
1. `finder.find(slug)` → not `phase.watches_pull_request()` → return it.
2. `config = configs.find()`; `review = pull_requests.find_review(slug, &config.review.bots)`; `None` → return task.
3. `store_unseen(slug, &review)`: `comments.list(slug)` → `ReviewComment::unseen(stored, review.comments)` → `comments.insert` each.
4. Merged → `closer.clean_up(&task)` → `Ok`: save `task.merged_outside(now)` or (in merging) `task.merged(method, now)`; `Err(WorkWouldBeLost)`: save `task.block_cleanup(msg, now)`. Closed → same with `pull_request_closed`.
5. Blocked → return task.
6. `basis = decider.basis(&task, &review)` (head, `reported_risks.len()`, `findings.list` → `asked_human` ids, `comments.list` → `Finding` outcomes with severity > Low); `route = decider.decide(&task, &review)` unless `route.is_decided_on(&basis)`; `task.with_route(route)`; `pull_requests.label(&pr, kind)` when `review.labels` lack `kind.label()` or hold the other.
7. Merging → `merge(task, review)` (step 9). Review → `ReviewVerdict::of(&task, &review, &comments.list(slug))`:
   - `Revise(reasons)` → `comments.save(handed_to(task.revise_round + 1))` for waiting ones (unless capped) → save `task.send_to_revise(reasons, config.review.max_rounds, now)`.
   - `Behind` → `worktrees.rebase(worktree)` then `worktrees.push(worktree)` → save `task.rebased(base, now)`; either fails → `Revise([Rebase])` as above.
   - `Ready { approved_by }` → save `task.start_merging(note, now)` → step 9.
   - `Waiting(wait)` → save `task.await_review(Some(wait))` only when it differs.
8. Return the saved task.
9. `merge(task)`: `review = find_review` again → `store_unseen` → `routed(task, &review)` (step 6 on the re-read pull request) → `ReviewVerdict::of` not `Ready` → save `task.postpone_merge(why)`; else `method = config.merging.method.or(pull_requests.find_merge_method()?)` → `pull_requests.merge(&review.pull_request, method)` → `Err` → save `task.fail_merge(gh error)`; `Ok` → `closer.clean_up(&task)` → save `task.merged(method)` or `block_cleanup`.

**`ReviewVerdict::of(task, review, comments)`** (pure): state Merged/Closed → `Merged`/`Closed`; reasons = [`Rebase` if Conflicting] + [`Ci` if `Failed`] + [`Comments` if any `waits()`] → non-empty → `Revise`; `behind_base > 0` → `Behind`; `Pending` → `Waiting(Checks)`; `Unknown` → `Waiting(Mergeability)`; route `Human` without an approval → `Waiting(Approval)`; else `Ready`. Approval (F3): standing verdicts = per non-bot author, the latest by time of their `review.decisions` and their valid `/approve` comments (`is_approval()`, not `from_factory`, `created_at > max(head_committed_at, task.entered_review_at())`, read as `Approved` of the head); any standing `ChangesRequested` with `commit == head` → none; else the earliest standing `Approved` with `commit == head` → its login.

**`GithubPullRequestRepository::find_review`** reviews: `APPROVED`/`CHANGES_REQUESTED` → `ReviewDecision`; summaries stored as comments only for `CHANGES_REQUESTED`, or `COMMENTED` with a non-blank body (F6); `PENDING`/`DISMISSED` neither.

**Config read** (F2): `TomlConfigRepository::find` → serde → `HumanPath::try_from(String)` → `Err(ValidationError)` → the read fails naming the file and `invalid human_paths glob '<glob>': …`; `touched_human_paths` uses `HumanPath::matches`.

**`RouteDecider::decide(task, review)`**: `config.review`; `findings.list(slug)` → `asked_human` → `decided_findings`; `comments.list(slug)` → outcomes `Finding` → finding severity > Low → `revised_findings`; `config.review.touched_human_paths(&review.files)`; `checks.run(&check, worktree)` for `human_checks_for(slug)` → failed names; `Route::decide(task.route.as_ref(), &evidence, config.review.auto_merge)`.

**Revise round**: `TaskRunner::drive` → `run_phase` (agent, phase `revise`) → `PhaseInstructions::find` (brief + `Revise round <task.revise_round>: <reasons>` + `comments.list` filtered `round == Some(task.revise_round)` + `REVISE_SKILL`) → agent runs `factory comment …` → `commands::comment` → `CommentRecorder::record(slug, draft)`: `finder.find` → phase `Revise`, not blocked → `comments.list` find id (not `from_factory`) → validate note, question/finding exist → `reply` given: `pull_requests.find(slug)` → `pull_requests.reply(&pr, &comment, text)` → `comments.insert(posted_by_factory(id, …))` → follow-up first time: `creator.create(description = note, derived free slug)` → `tasks.save(child.as_follow_up_of(slug))` → `comments.save(comment.answered(outcome))` → `tasks.save(task.comment_answered(…))`. Agent → `factory report done --complexity …` → `OutcomeReporter::report(slug, Done, note, risk)` → `Task::report` → run's `settle` → `TaskAdvancer::advance` → `GateChecker::check` (revise: questions answered, work pushed via `worktrees.find` + `pull_requests.find`, comments answered via `comments.list` round == `revise_round`, findings settled, declared, build/test/lint) → `Task::advance` → `review` (risk stored). `drive` loop: `waits_on_pull_request` → `watcher.watch(slug)` → still waiting → run ends.

**`factory route <task> <kind>`**: `commands::route` → `RouteKind::parse` → `RouteSetter::set(slug, kind, reason)`: `finder.find` → phase not backlog/terminal → `Human` → `Route::forced_human(task.route, reason, basis)`; `Auto` → `pull_requests.find_review` (when a PR exists) → `decider.set_auto(&task, review)` → `Err(reasons)` → `TaskError::HumanRouteRequired(joined)`; → `tasks.save(task.with_route(route, now))` → `pull_requests.label` when a PR is open.

**`factory approve <task>`**: `TaskApprover::approve(slug)` → phase `Review` else `IllegalMove { action: "approve" }` → `pull_requests.find(slug)` → `pull_requests.comment(&pr, "/approve")` → task unchanged.

**`factory run <task>` on review**: `Scheduler::run` → `ensure_runnable` → `TaskRunner::run` → `drive`: `waits_on_pull_request` → `watcher.watch` → moved to `revise` → agent loop; else end.

**Desktop**: `RouteSection` "Needs a person" → `app.act(() => factory.setRoute(p, s, "human"))` → `POST …/route {route}`; refusal `human-route-required` → `app.notice(message)`. "Approve" → `factory.approve` → `POST …/approve`. Overview → `useTaskData` loads `factory.comments(p, s)` → `GET …/comments` → `CommentsPanel`.

## Test Plan

### 1. Through the entry point

Core API (`crates/factory-core/src/api/tests.rs`, `Api::execute` with fakes):
- `it_should_store_the_risk_reported_with_done_once_the_gate_passes`: publishing `done --complexity medium …` → task in review, `pull_request_url`, `complexity` medium, one `ReportedRisk` with `deploy_steps`.
- `it_should_fail_to_report_a_risk_outside_publishing_and_revise`: building → `risk-not-reportable`, task unchanged.
- `it_should_fail_to_report_a_complexity_without_its_reason`: `invalid-input` `--complexity needs --complexity-reason`.
- `it_should_fail_to_report_risk_flags_without_a_complexity`: `--deploy-steps` alone → `invalid-input`.
- `it_should_move_a_task_back_to_review_when_revise_is_done`: revise `done` + passing gate → review, `revise_rounds` kept, risk appended.
- `it_should_pass_the_revise_gate_once_work_is_pushed_and_comments_answered`: whole `GateView` of the revise gate.
- `it_should_fail_work_pushed_if_the_head_is_not_on_the_pull_request`: detail `9e8d7c6 is not pushed: the pull request is at 3f2a1c0`.
- `it_should_fail_comments_answered_while_a_comment_of_the_round_waits`: detail `unanswered: c7`.
- `it_should_record_a_comment_outcome_and_post_its_reply`: comment view, fake replies, stored factory reply, history `comment r12 done: renamed`.
- `it_should_create_a_linked_backlog_task_for_a_follow_up`: new backlog task `follow_up_of`, outcome `follow_up`, history note.
- `it_should_create_the_follow_up_once_if_its_outcome_is_recorded_again`: second record replaces outcome, one backlog task.
- `it_should_record_a_finding_outcome_naming_its_finding`.
- `it_should_fail_to_record_a_question_outcome_without_its_question`.
- `it_should_fail_to_record_an_outcome_for_an_unknown_comment`: `comment-not-found`.
- `it_should_fail_to_record_a_comment_outcome_outside_revise`: `illegal-move`.
- `it_should_record_nothing_if_the_reply_cannot_be_posted`: `internal`, comment without outcome.
- `it_should_list_the_comments_of_a_task_without_the_factory_s_replies`: `CommentListView` with `waiting`.
- `it_should_force_the_route_to_human`: route human `forced by a person: …`, history, label on the fake PR.
- `it_should_set_the_route_back_to_auto_if_no_rule_applies`.
- `it_should_fail_to_set_the_route_to_auto_if_a_hard_rule_applies`: `human-route-required` with the human-path reason.
- `it_should_fail_to_set_the_route_to_auto_above_the_project_limit`: `auto_merge = never`.
- `it_should_post_an_approve_comment`: fake comments `["/approve"]`, task unchanged.
- `it_should_fail_to_approve_a_task_outside_review`.
- `it_should_record_a_finding_in_revise`: F3, `asked_human` true for needs-decision.
- `it_should_fail_to_decide_plan_on_a_finding_in_revise`: `plan-not-allowed`.
- `it_should_ask_a_question_in_revise`.
- `it_should_give_the_revise_round_s_reasons_and_comments_in_the_instructions`.
- `it_should_show_the_route_and_next_steps_of_a_task_in_review`: whole `TaskView` (route, `waits_on`, next steps for auto and human routes).
- `it_should_close_a_task_in_review_whose_pull_request_is_merged` (replaces the published close test).

Watcher (`crates/factory-core/src/domain/services/pull_request_watcher.rs`, real file repositories, fake `gh`/git/checks):
- `it_should_leave_a_task_unchanged_while_ci_runs`.
- `it_should_send_a_task_to_revise_for_a_comment_waiting_for_an_outcome`.
- `it_should_send_a_task_to_revise_for_changes_requested`.
- `it_should_send_a_task_to_revise_for_conflicts`.
- `it_should_send_a_task_to_revise_for_red_ci`.
- `it_should_send_a_task_to_revise_once_for_several_reasons`: history `revise: rebase, ci, comments`, comments stamped with round 1.
- `it_should_rebase_and_push_a_task_that_is_only_behind`: fake worktree rebased + pushed, history `rebased: onto main`, round count unchanged.
- `it_should_send_a_task_to_revise_if_its_rebase_stops`.
- `it_should_not_wait_on_a_comment_with_an_outcome_or_a_factory_reply`.
- `it_should_wait_on_a_new_comment_in_an_answered_thread`.
- `it_should_decide_the_route_when_it_first_sees_the_task`: route auto, history `route auto`, label `route:auto`.
- `it_should_decide_human_for_touched_human_paths_and_failing_human_checks`.
- `it_should_keep_a_human_route_human_when_a_rule_stops_applying`.
- `it_should_decide_human_for_a_task_stored_as_published_without_complexity`.
- `it_should_merge_a_ready_task_on_an_auto_route`: merging then closed, `merged: squash`, merge pinned to head, worktree deleted.
- `it_should_merge_with_the_repository_s_method_if_none_is_set`.
- `it_should_wait_for_approval_on_a_human_route`: `waiting_for` approval, `waits_on` human, no history added.
- `it_should_merge_a_human_route_approved_on_github_after_the_last_push`.
- `it_should_merge_a_human_route_approved_with_an_approve_comment`.
- `it_should_ignore_an_approval_before_the_last_push`.
- `it_should_ignore_an_approval_from_a_bot`.
- `it_should_block_a_task_in_review_if_the_merge_fails`: `merge failed: …`, one merge call.
- `it_should_postpone_the_merge_if_the_task_is_not_ready_any_more`.
- `it_should_close_a_task_merged_outside_the_factory`.
- `it_should_close_a_task_whose_pull_request_was_closed_even_if_blocked`.
- `it_should_block_a_merged_task_whose_worktree_has_uncommitted_files`.
- `it_should_block_a_task_in_review_at_the_round_cap`.
- `it_should_start_a_round_again_once_a_capped_task_is_answered`.
- `it_should_fail_a_watch_and_change_nothing_if_gh_fails`.
- `it_should_decide_the_route_again_after_a_finding_outcome_without_a_push` (F1): auto route, comment `r15` outcome `finding` F4 medium, same head and reports → route human `revise finding F4 is medium`, history `route human: …`, `waiting_for` approval, no merge call.
- `it_should_decide_the_route_again_after_a_needs_decision_finding_without_a_push` (F1): F5 `asked_human`, same head → route human `finding F5 needed a decision`.
- `it_should_not_run_human_checks_again_if_the_basis_is_unchanged` (F1): second watch with the same head, reports, findings and outcomes → fake check runner called once.
- `it_should_decide_the_route_again_before_merging_a_new_head` (F1): task in merging on an auto route decided on head A, re-read pull request at head B touching `migrations/**` → route human, `merge postponed`, no merge call.
- `it_should_wait_for_approval_while_a_change_request_on_the_head_stands` (F3): alice `Approved` then `ChangesRequested` on head, no waiting comment → `waiting_for` approval, no merge call.
- `it_should_stamp_comments_with_a_round_number_an_answer_does_not_reset` (F10): `revise_round` 3, `revise_rounds` 3 answered to 0, new comment `c20` → task in revise with `revise_round` 4, `revise_rounds` 1, `c20` round 4, `r12` keeps round 1.

Core API, after the watcher (`api/tests.rs`):
- `it_should_give_only_the_new_round_s_comments_after_a_capped_task_is_answered` (F10): instructions show `Revise round 4: comments` and `c20` only, not `r12` of round 1.
- `it_should_check_only_the_current_round_s_comments_in_the_revise_gate` (F10): `r12` answered in round 1, task in revise round 4 (`revise_rounds` 1) with `c20` answered → `comments answered` passes with `1 comment(s) answered`; with `c20` unanswered it fails with `unanswered: c20`.

Runner (`crates/factory-core/src/domain/services/task_runner.rs`):
- `it_should_run_every_phase_until_the_pull_request_is_open` (changed: ends in review after one watch).
- `it_should_watch_a_task_in_review_and_run_its_revise_agent`.

Scheduler (`crates/factory-server/src/scheduler/tests.rs`):
- `it_should_watch_a_task_in_review_when_its_watch_is_due`.
- `it_should_not_watch_a_task_watched_less_than_poll_secs_ago`.
- `it_should_start_a_revise_agent_after_a_watch_sends_a_task_to_revise`.
- `it_should_record_a_failed_watch_as_the_task_s_problem`.
- `it_should_watch_pull_requests_while_paused`.

CLI (`crates/factory-cli/src/cli/*.rs`):
- `report.rs` `it_should_send_the_risk_of_a_pull_request`.
- `comment.rs` `it_should_record_the_outcome_of_a_comment`: text `r12  done: renamed`.
- `comments.rs` `it_should_print_each_comment_with_its_outcome`.
- `route.rs` `it_should_print_the_task_with_its_route`; `it_should_fail_if_the_route_is_unknown`.
- `approve.rs` `it_should_approve_a_task_in_review`.
- `run.rs` `it_should_watch_a_task_in_review_at_once`; `it_should_follow_a_task_through_review_until_it_is_closed`.
- `config.rs` `it_should_show_the_review_and_merging_config`.
- `http_transport.rs` `it_should_answer_every_command_as_the_api_does` (extended with comment, comments, route, approve, report risk).

Desktop (component tests):
- `board/Board.test.tsx` `it("should show the review, revise and merging columns")`.
- `board/TaskCard.test.tsx` `it("should show the route and offer only the pull request on a review card")`.
- `board/WaitingStrip.test.tsx` `it("should ask to review a pull request that waits for approval")`.
- `board/EmptyProject.test.tsx` `it("should list who moves a task in each phase")` (changed).
- `task/TaskAside.test.tsx` `it("should show the route with its reasons and complexity")`; `it("should force a person on an auto route")`; `it("should show a refused auto route as a notice")`; `it("should approve a pull request waiting for approval")`; `it("should check a task in review now")`; `it("should close a task blocked in merging if merged")`.
- `task/TaskScreen.test.tsx` `it("should list the comments of the pull request with their outcomes")`; `it("should open the follow-up task of a comment")`.

### 2. Real adapters

`crates/factory-core/src/infrastructure/repositories/github_pull_request_repository.rs` (script `gh` with recorded JSON):
- `it_should_find_the_head_of_the_pull_request`.
- `it_should_read_the_review_of_a_pull_request`: whole `PullRequestReview` from `pr view` + compare + reviews + pulls/comments + issues/comments fixtures.
- `it_should_read_checks_as_failed_pending_or_passed`.
- `it_should_read_bots_from_their_github_type_login_and_the_configured_list`.
- `it_should_merge_pinned_to_the_head_commit`.
- `it_should_find_the_first_merge_method_the_repository_allows`.
- `it_should_create_the_route_label_and_swap_it`.
- `it_should_reply_in_an_inline_thread_and_return_its_id`.
- `it_should_reply_to_a_conversation_comment_quoting_it`.
- `it_should_post_a_comment`.
- `it_should_fail_to_merge_if_gh_refuses`.
- `it_should_read_review_decisions_and_no_approving_summary` (F3, F6): reviews fixture with `APPROVED` "LGTM", `CHANGES_REQUESTED` "split this up", `COMMENTED` "nit", `COMMENTED` empty, `DISMISSED` → `decisions` [approved, changes requested] oldest first; comments only `v` of the change request and of "nit".
- `it_should_read_the_review_of_a_pull_request` (changed: `decisions` instead of `approvals`).

`git_worktree_repository.rs` (real git, local bare `origin`):
- `it_should_rebase_a_branch_onto_its_fetched_base_and_push_it`.
- `it_should_abort_a_rebase_that_conflicts`.
- `it_should_refuse_to_rebase_a_worktree_with_uncommitted_files`.

`file_comment_repository.rs`:
- `it_should_store_comments_and_read_them_back_oldest_first`.
- `it_should_read_no_comments_for_a_task_without_the_file`.

`file_task_repository.rs`: `it_should_read_a_task_stored_as_published_as_in_review`.

`file_finding_repository.rs`: `it_should_read_a_finding_stored_before_asked_human_as_not_asked`.

`toml_config_repository.rs`:
- `it_should_read_the_review_and_merging_tables`.
- `it_should_refuse_an_unknown_auto_merge`.
- `it_should_hint_revise_review_and_merging_in_a_fresh_config`.
- `it_should_refuse_an_invalid_human_paths_glob` (F2): `human_paths = ["**.sql"]` → read fails naming the file and `invalid human_paths glob '**.sql'`.

### 3. Below the entry point

- `domain/task/route.rs`: `it_should_decide_auto_if_no_rule_applies`; `it_should_decide_human_for_each_hard_rule`; `it_should_decide_human_above_the_limit_or_with_never`; `it_should_keep_a_human_route_and_add_its_new_reasons`; `it_should_start_afresh_after_a_person_set_auto`; `it_should_refuse_auto_while_a_rule_applies`.
- `domain/pull_request/review_verdict.rs`: `it_should_order_revise_reasons_rebase_ci_comments`; `it_should_count_an_approve_comment_only_after_the_head_and_the_review_entry`; `it_should_count_only_each_person_s_latest_decision` (F3: approve then change request → waiting; change request then approve → ready; approve then a later `/approve` by the requester lifts their request); `it_should_not_count_an_approval_while_another_person_s_change_request_stands` (F3); `it_should_ignore_a_bot_s_change_request_for_approval` (F3).
- `domain/config/human_path.rs` (F2): `it_should_accept_valid_globs`; `it_should_fail_if_the_glob_is_invalid` (`**.sql`, `migrations**`, `[a`, exact messages).
- `domain/task/complexity.rs`: `it_should_parse_every_complexity`; `it_should_fail_if_complexity_is_unknown`.
- `domain/review_comment/comment_id.rs`: `it_should_accept_ids_of_each_kind`; `it_should_fail_if_the_id_is_malformed`.
- `domain/review_comment/review_comment.rs`: `it_should_read_an_approve_command_from_the_first_line`.
- `domain/config/review_config.rs`: `it_should_match_human_paths_across_folders_only_with_double_star`.
- `domain/task/phase.rs`: `it_should_allow_only_the_transitions_in_the_table`, `it_should_cap_rounds_only_where_an_agent_works` (changed).
- `apps/desktop/src/board/task-text.test.ts`: `it("should derive the needs of review, revise and merging tasks")`; `it("should say the status of review needs")`; `it("should say the review history events")`.
- `apps/desktop/src/task/route-text.test.ts`: `it("should name the route and the move that changes it")`.
- `apps/desktop/src/task/comment-text.test.ts`: `it("should say each comment outcome")`.

### 4. End to end

`e2e-tests/tests/` (fake `gh` and fake agent learn review calls):
- `happy-path.spec.js` (changed): the task goes on from Publishing through Review to Closed, merged by the factory with route auto.
- `review.spec.js` `a review comment sends the pull request to revise and it merges after`.
- `review.spec.js` `a pull request that needs a person merges once approved from the task screen`.
