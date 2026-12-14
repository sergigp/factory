use std::iter::once;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::complexity::Complexity;
use super::ending::Ending;
use super::errors::TaskError;
use super::history_details::HistoryDetails;
use super::history_entry::HistoryEntry;
use super::human_wait::HumanWait;
use super::next_mover::NextMover;
use super::next_step::NextStep;
use super::outcome::Outcome;
use super::phase::Phase;
use super::phase_clock::PhaseClock;
use super::plan_gap::PlanGap;
use super::report::Report;
use super::reported_risk::ReportedRisk;
use super::review_wait::ReviewWait;
use super::revise_reason::ReviseReason;
use super::risk_report::RiskReport;
use super::route::Route;
use super::route_kind::RouteKind;
use super::stall_exit::StallExit;
use super::task_description::TaskDescription;
use super::task_number::TaskNumber;
use super::task_slug::TaskSlug;
use super::task_title::TaskTitle;
use super::task_usage::TaskUsage;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::gate::gate_report::GateReport;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::worktree::worktree::MISSING_WORKTREE;

/// Days an ended task stays on the board, today included, before the archive takes it.
pub const BOARD_DAYS: i64 = 7;

pub(crate) const GATE_FAILED: &str = "gate failed";
pub(crate) const AGENT_STARTED: &str = "agent started";
pub(crate) const REPORTED_PREFIX: &str = "reported ";
pub(crate) const AGENT_STALLED: &str = "agent stalled";
pub(crate) const WORKTREE_MISSING: &str = "worktree missing";
pub(crate) const ANSWERED: &str = "answered";
pub(crate) const EDITED: &str = "edited";
const PULL_REQUEST_CLOSED: &str = "pull request closed";
const ROUND_CAP_REACHED: &str = "round cap reached";
pub(crate) const AUTO_BUILD: &str = "auto build";
const PLAN_REVISED: &str = "plan revised after: ";

/// One deliverable moving through the factory. Every move is a transition
/// here, so an illegal move cannot be represented by calling code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub slug: TaskSlug,
    /// Its short number in the project. Absent in records stored before
    /// numbers, until they are numbered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<TaskNumber>,
    /// A short name, made by the title agent. Absent until it is made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<TaskTitle>,
    pub description: TaskDescription,
    pub phase: Phase,
    /// Why the task waits for a human. While set, the task is paused in its
    /// phase.
    #[serde(alias = "needs_human")]
    pub blocked: Option<String>,
    /// Failed gates since the task entered its phase, or since a human answered.
    pub failed_gates: u32,
    pub reported: Option<Report>,
    pub pull_request_url: Option<String>,
    /// Where the task's worktree is, while it has one.
    #[serde(default)]
    pub worktree_path: Option<String>,
    /// What the task entered its phase with: feedback on a plan, the reason
    /// for a plan gap.
    #[serde(default)]
    pub note: Option<String>,
    /// What a human wrote, beyond their answers, when they last resumed the
    /// task in this phase.
    #[serde(default)]
    pub comment: Option<String>,
    pub history: Vec<HistoryEntry>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Whether the pull request merges alone, decided in review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<Route>,
    /// Every risk reported with a passed gate, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reported_risks: Vec<ReportedRisk>,
    /// Revise rounds since the task entered review or a human answered.
    #[serde(default)]
    pub revise_rounds: u32,
    /// The number of the last revise round; never reset, so each round of a
    /// task has its own number.
    #[serde(default)]
    pub revise_round: u32,
    /// Why the last revise round started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revise_reasons: Vec<ReviseReason>,
    /// What a task in review waits for before it can merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "waiting_for")]
    pub review_wait: Option<ReviewWait>,
    /// The task whose pull request comment this one follows up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up_of: Option<TaskSlug>,
    /// The pull request as the last watch read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_request_status: Option<PullRequestStatus>,
    /// What agents spent on it. None in records stored before usage, until
    /// the start-up backfill fills it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<TaskUsage>,
    /// Chosen at creation: a plan that passes its gate goes to building
    /// without approval.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_build: bool,
}

impl Task {
    pub fn create(slug: TaskSlug, description: TaskDescription, now: DateTime<Utc>) -> Self {
        Self {
            slug,
            number: None,
            title: None,
            description,
            phase: Phase::Backlog,
            blocked: None,
            failed_gates: 0,
            reported: None,
            pull_request_url: None,
            worktree_path: None,
            note: None,
            comment: None,
            history: vec![HistoryEntry {
                details: None,
                at: now,
                event: "created".to_string(),
                from: Phase::Backlog,
                to: Phase::Backlog,
                note: None,
            }],
            created_at: now,
            updated_at: now,
            route: None,
            reported_risks: vec![],
            revise_rounds: 0,
            revise_round: 0,
            revise_reasons: vec![],
            review_wait: None,
            follow_up_of: None,
            pull_request_status: None,
            usage: Some(TaskUsage::default()),
            auto_build: false,
        }
    }

    /// Not a move: set once by the creator, right after `create`.
    pub fn with_auto_build(self, auto_build: bool) -> Self {
        Self { auto_build, ..self }
    }

    /// The time of the latest history entry moving it into closed or
    /// cancelled; None unless the task is in one of them.
    pub fn ended_at(&self) -> Option<DateTime<Utc>> {
        self.closing_entry().map(|entry| entry.at)
    }

    /// The task's branch, kept by its cancel: Some(slug) when its closing
    /// entry moved it to cancelled from a phase that has a worktree.
    pub fn kept_branch(&self) -> Option<String> {
        self.closing_entry()
            .filter(|entry| entry.to == Phase::Cancelled && entry.from.has_worktree())
            .map(|_| self.slug.to_string())
    }

    /// Cancelled; PullRequestClosed when the closing entry is `pull request
    /// closed`; Merged for any other close. None if not ended.
    pub fn ending(&self) -> Option<Ending> {
        self.closing_entry().map(|entry| match entry.to {
            Phase::Cancelled => Ending::Cancelled,
            _ if entry.event == PULL_REQUEST_CLOSED => Ending::PullRequestClosed,
            _ => Ending::Merged,
        })
    }

    /// Ended before the board's days: before `start_of_today` - (BOARD_DAYS - 1) days.
    pub fn is_archived(&self, start_of_today: DateTime<Utc>) -> bool {
        let board_start = start_of_today - chrono::Duration::days(BOARD_DAYS - 1);
        self.ended_at().is_some_and(|ended| ended < board_start)
    }

    /// Not a move. Adds a session to its phase; a task with no usage yet
    /// is left to the backfill.
    pub fn with_session_usage(self, phase: Phase, cost_micros: u64, seconds: u64) -> Self {
        Self {
            usage: self
                .usage
                .map(|usage| usage.with_session(phase, cost_micros, seconds)),
            ..self
        }
    }

    /// Not a move.
    pub fn with_usage(self, usage: TaskUsage) -> Self {
        Self {
            usage: Some(usage),
            ..self
        }
    }

    /// Not a move: no history, no `updated_at`.
    pub fn with_pull_request_status(self, status: PullRequestStatus) -> Self {
        Self {
            pull_request_status: Some(status),
            ..self
        }
    }

    /// Not a move: the factory merged or closed the pull request itself,
    /// so the last read state is stale. A task never watched stays so.
    pub fn with_pull_request_state(self, state: PullRequestState) -> Self {
        Self {
            pull_request_status: self
                .pull_request_status
                .map(|status| status.in_state(state)),
            ..self
        }
    }

    pub fn plan(self, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_phase(Phase::Backlog, "plan")?;
        Ok(self.moved_to(Phase::Planning, "started", None, now))
    }

    /// A human rewrites the description of a backlog task. A new description
    /// clears the title and records `edited`; the same one changes nothing.
    /// Fails with `IllegalMove { action: "edit", .. }` outside the backlog.
    pub fn edit(self, description: TaskDescription, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_phase(Phase::Backlog, "edit")?;
        if description == self.description {
            return Ok(self);
        }
        Ok(Self {
            description,
            title: None,
            ..self.recorded(EDITED, None, now)
        })
    }

    /// A human approves the plan, which starts the build.
    pub fn build(self, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_phase(Phase::ReadyToBuild, "build")?;
        let revised = self.note.clone().filter(|_| self.was_built());
        Ok(self.moved_to(Phase::Building, "approved", revised, now))
    }

    pub fn give_feedback(self, feedback: String, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_phase(Phase::ReadyToBuild, "give feedback on")?;
        Ok(self.moved_to(Phase::Planning, "feedback", Some(feedback), now))
    }

    /// Records the outcome an agent reports. Needs human blocks the task at
    /// once; any other outcome waits for `advance`.
    pub fn report(
        self,
        outcome: Outcome,
        note: Option<String>,
        risk: Option<RiskReport>,
        human_wait: HumanWait,
        now: DateTime<Utc>,
    ) -> Result<Self, TaskError> {
        self.ensure_not_waiting()?;
        if risk.is_some() && !self.phase.reports_risk() {
            return Err(TaskError::RiskNotReportable(self.phase));
        }
        match outcome {
            Outcome::NeedsHuman => self.block(note, human_wait, now),
            _ => self.record_report(outcome, note, risk, now),
        }
    }

    /// Acts on the reported outcome. A failed gate keeps the task in its
    /// phase and counts a round; past the cap the task is blocked. A plan
    /// that passes on an auto-build task goes to building at once.
    pub fn advance(self, gate: &GateReport, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_not_waiting()?;
        let report = self
            .reported
            .clone()
            .ok_or(TaskError::NoOutcomeReported(self.phase))?;
        let to = self.next_phase(report.outcome)?;
        if !gate.passed() {
            return Ok(self.fail_gate(gate, now));
        }

        let reported_risks = self.reported_risks_with(report.risk.clone(), now);
        if self.auto_build && to == Phase::ReadyToBuild {
            // The note `build` would leave: the planner's own is not one.
            let note = self.revised_plan_note(to).filter(|_| self.was_built());
            return Ok(Self {
                reported_risks,
                ..self.moved_to(Phase::Building, AUTO_BUILD, note, now)
            });
        }
        let note = report.note.clone().or_else(|| self.revised_plan_note(to));
        let moved = Self {
            reported_risks,
            ..self.moved_to(to, report.outcome.as_str(), note, now)
        };
        Ok(match report.outcome {
            Outcome::PlanGap => Self {
                blocked: Some(plan_gap_reason(report.note)),
                ..moved
            },
            _ => moved,
        })
    }

    /// A human resumes the task. The answer goes to the history; what they
    /// wrote beyond answering stays on the task for the agent that resumes,
    /// or else what they wrote with a partial answer since it got blocked.
    pub fn answer(
        self,
        answer: Option<String>,
        comment: Option<String>,
        now: DateTime<Utc>,
    ) -> Result<Self, TaskError> {
        self.ensure_blocked()?;
        let revise_rounds = match self.phase {
            Phase::Review => 0,
            _ => self.revise_rounds,
        };
        Ok(Self {
            blocked: None,
            failed_gates: 0,
            revise_rounds,
            comment: given(comment).or_else(|| self.comment.clone()),
            ..self.recorded(ANSWERED, answer, now)
        })
    }

    /// A human answers or decides without resuming the task: a question or
    /// a finding still waits, or the task was not blocked at all.
    pub fn decide(self, decisions: String, comment: Option<String>, now: DateTime<Utc>) -> Self {
        let comment = given(comment).or_else(|| self.comment.clone());
        Self {
            comment,
            ..self.recorded("decided", Some(decisions), now)
        }
    }

    /// The factory started an agent for the task's phase.
    pub fn agent_started(self, now: DateTime<Utc>) -> Self {
        self.recorded(AGENT_STARTED, None, now)
    }

    /// The task's worktree is gone: no agent can work, a human must.
    pub fn lose_worktree(self, now: DateTime<Utc>) -> Self {
        Self {
            blocked: Some(MISSING_WORKTREE.to_string()),
            ..self.recorded(WORKTREE_MISSING, None, now)
        }
    }

    /// The phase's agent ended and left nothing for the factory to act on.
    /// It counts as a round, like a failed gate; past the cap the task is
    /// blocked.
    pub fn stall(self, reason: String, exit: StallExit, now: DateTime<Utc>) -> Self {
        let phase = self.phase;
        let failed_gates = self.failed_gates + 1;
        let blocked = phase
            .round_cap()
            .filter(|cap| failed_gates > *cap)
            .map(|_| format!("round cap reached in {phase}; {reason}"));
        Self {
            failed_gates,
            reported: None,
            ..self
                .recorded_with(
                    AGENT_STALLED,
                    Some(reason),
                    HistoryDetails::AgentStalled { exit },
                    now,
                )
                .blocked_by(blocked)
        }
    }

    /// The pull request was merged: the task has nothing left to do.
    pub fn close(self, now: DateTime<Utc>) -> Result<Self, TaskError> {
        if !self.phase.watches_pull_request() {
            return Err(TaskError::IllegalMove {
                action: "close",
                phase: self.phase,
            });
        }
        Ok(self.moved_to(Phase::Closed, "closed", None, now))
    }

    pub fn cancel(self, now: DateTime<Utc>) -> Result<Self, TaskError> {
        if self.phase.is_terminal() {
            return Err(TaskError::IllegalMove {
                action: "cancel",
                phase: self.phase,
            });
        }
        Ok(self.moved_to(Phase::Cancelled, "cancelled", None, now))
    }

    /// A watch found a reason for a revise round; past the round cap the
    /// task is blocked in review instead.
    pub fn send_to_revise(
        self,
        reasons: Vec<ReviseReason>,
        max_rounds: u32,
        now: DateTime<Utc>,
    ) -> Self {
        let said = reasons
            .iter()
            .map(|reason| reason.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if self.revise_rounds >= max_rounds {
            let blocked = format!(
                "round cap reached in review: {} revise round(s); {said}",
                self.revise_rounds
            );
            return Self {
                review_wait: None,
                ..self
                    .recorded(ROUND_CAP_REACHED, Some(said), now)
                    .blocked_by(Some(blocked))
            };
        }
        let revise_rounds = self.revise_rounds + 1;
        let revise_round = self.revise_round + 1;
        Self {
            revise_rounds,
            revise_round,
            revise_reasons: reasons,
            review_wait: None,
            ..self.moved_to(Phase::Revise, "revise", Some(said), now)
        }
    }

    /// The factory brought the branch up to date with its base.
    pub fn rebased(self, base_branch: &str, now: DateTime<Utc>) -> Self {
        self.recorded("rebased", Some(format!("onto {base_branch}")), now)
    }

    /// Records the route; history only when its kind or reasons change.
    pub fn with_route(self, route: Route, now: DateTime<Utc>) -> Self {
        let changed = self.route.as_ref().is_none_or(|previous| {
            previous.kind != route.kind || previous.reasons != route.reasons
        });
        let routed = match changed {
            true => self.recorded(
                &format!("route {}", route.kind.as_str()),
                Some(route_note(&route)),
                now,
            ),
            false => self,
        };
        Self {
            route: Some(route),
            ..routed
        }
    }

    /// What the task waits for in review. Not a move: no history, no
    /// `updated_at`.
    pub fn await_review(self, wait: Option<ReviewWait>) -> Self {
        Self {
            review_wait: wait,
            ..self
        }
    }

    /// The pull request is ready for its route: the factory merges it.
    pub fn start_merging(self, note: String, now: DateTime<Utc>) -> Result<Self, TaskError> {
        self.ensure_phase(Phase::Review, "merge")?;
        Ok(Self {
            review_wait: None,
            ..self.moved_to(Phase::Merging, "ready to merge", Some(note), now)
        })
    }

    /// Back to review: the pull request was not ready any more.
    pub fn postpone_merge(self, why: String, now: DateTime<Utc>) -> Self {
        self.moved_to(Phase::Review, "merge postponed", Some(why), now)
    }

    /// Back to review, blocked: `gh` refused the merge.
    pub fn fail_merge(self, error: String, now: DateTime<Utc>) -> Self {
        let blocked = format!("merge failed: {error}");
        self.moved_to(Phase::Review, "merge failed", Some(error), now)
            .blocked_by(Some(blocked))
    }

    /// The factory merged the pull request and cleaned up.
    pub fn merged(self, method: MergeMethod, now: DateTime<Utc>) -> Self {
        self.with_pull_request_state(PullRequestState::Merged)
            .moved_to(
                Phase::Closed,
                "merged",
                Some(method.as_str().to_string()),
                now,
            )
    }

    /// Someone merged the pull request outside the factory.
    pub fn merged_outside(self, now: DateTime<Utc>) -> Self {
        self.moved_to(Phase::Closed, "merged outside", None, now)
    }

    /// Someone closed the pull request without merging it.
    pub fn pull_request_closed(self, now: DateTime<Utc>) -> Self {
        self.moved_to(Phase::Closed, PULL_REQUEST_CLOSED, None, now)
    }

    /// The cleanup after a merge found work that would be lost: the task
    /// stays in its phase for a person to clean up and close it.
    pub fn block_cleanup(self, reason: String, now: DateTime<Utc>) -> Self {
        Self {
            updated_at: now,
            ..self.blocked_by(Some(reason))
        }
    }

    /// A revise agent recorded the outcome of a comment.
    pub fn comment_answered(
        self,
        id: &CommentId,
        outcome: CommentOutcomeKind,
        note: String,
        follow_up: Option<&TaskSlug>,
        now: DateTime<Utc>,
    ) -> Self {
        let note = match follow_up {
            Some(follow_up) => format!("{note} (follow-up {follow_up})"),
            None => note,
        };
        self.recorded(&format!("comment {id} {outcome}"), Some(note), now)
    }

    /// A backlog task made from a comment of `parent`'s pull request.
    pub fn as_follow_up_of(self, parent: TaskSlug) -> Self {
        Self {
            follow_up_of: Some(parent),
            ..self
        }
    }

    /// The highest complexity ever reported.
    pub fn highest_complexity(&self) -> Option<Complexity> {
        self.reported_risks
            .iter()
            .map(|reported| reported.risk.complexity)
            .max()
    }

    /// When the task last entered review.
    pub fn entered_review_at(&self) -> Option<DateTime<Utc>> {
        self.history
            .iter()
            .rev()
            .find(|entry| entry.to == Phase::Review && entry.from != Phase::Review)
            .map(|entry| entry.at)
    }

    /// Whether the next move is the factory's watch of the pull request.
    pub fn waits_on_pull_request(&self) -> bool {
        self.next_mover() == NextMover::PullRequest
    }

    /// Ok when a run has something to do: an agent's work, or a pull
    /// request to watch.
    pub fn ensure_runnable(&self) -> Result<(), TaskError> {
        match self.waits_on_pull_request() {
            true => Ok(()),
            false => self.ensure_waits_on_agent(),
        }
    }

    pub fn with_pull_request_url(self, url: String) -> Self {
        Self {
            pull_request_url: Some(url),
            ..self
        }
    }

    pub fn with_worktree_path(self, path: Option<String>) -> Self {
        Self {
            worktree_path: path,
            ..self
        }
    }

    /// Numbers the task. Not a move: neither `updated_at` nor the history change.
    pub fn with_number(self, number: TaskNumber) -> Self {
        Self {
            number: Some(number),
            ..self
        }
    }

    /// Names the task. Not a move: neither `updated_at` nor the history change.
    pub fn with_title(self, title: TaskTitle) -> Self {
        Self {
            title: Some(title),
            ..self
        }
    }

    /// Whether the next move is a human's: a decision, an answer, or the
    /// approval of a pull request on a human route.
    pub fn waits_on_human(&self) -> bool {
        self.is_blocked()
            || matches!(self.phase, Phase::Backlog | Phase::ReadyToBuild)
            || (self.phase == Phase::Review && self.review_wait == Some(ReviewWait::Approval))
    }

    /// Who makes the next move: a human answering or deciding, an agent
    /// doing the phase's work, the factory watching the pull request, or
    /// nobody once the task is over.
    pub fn next_mover(&self) -> NextMover {
        match self.phase {
            phase if phase.is_terminal() => NextMover::Nobody,
            _ if self.waits_on_human() => NextMover::Human,
            Phase::Review | Phase::Merging => NextMover::PullRequest,
            _ => NextMover::Agent,
        }
    }

    /// Whether the next move is an agent's: the phase has work to do and
    /// nothing waits on a human.
    pub fn waits_on_agent(&self) -> bool {
        self.next_mover() == NextMover::Agent
    }

    /// The time of the latest `agent started` history entry.
    pub fn agent_started_at(&self) -> Option<DateTime<Utc>> {
        self.history
            .iter()
            .rev()
            .find(|entry| entry.is_agent_start())
            .map(|entry| entry.at)
    }

    /// The phase clock, in a phase an agent works in (`has_playbook`); None
    /// otherwise. Stopped whenever `blocked` is set.
    pub fn phase_clock(&self) -> Option<PhaseClock> {
        self.phase
            .has_playbook()
            .then(|| PhaseClock::replay(self.phase, &self.history))
    }

    /// The plan gap blocking the task: its latest phase move is a
    /// `plan-gap` entry and `blocked` is still `plan_gap_reason(<its note>)`.
    pub fn plan_gap(&self) -> Option<PlanGap> {
        self.history
            .iter()
            .rev()
            .find(|entry| entry.from != entry.to)
            .filter(|entry| {
                entry.event == Outcome::PlanGap.as_str()
                    && self.blocked == Some(plan_gap_reason(entry.note.clone()))
            })
            .map(|entry| PlanGap {
                from: entry.from,
                reason: entry.note.clone(),
            })
    }

    /// Fails if the next move is not an agent's, saying why there is
    /// nothing to run: the task waits for an answer, or no agent works in
    /// its phase.
    pub fn ensure_waits_on_agent(&self) -> Result<(), TaskError> {
        if self.waits_on_agent() {
            return Ok(());
        }
        match &self.blocked {
            Some(reason) if !self.phase.is_terminal() => Err(TaskError::Blocked(reason.clone())),
            _ => Err(TaskError::NoAgentWorks(self.phase)),
        }
    }

    /// The checks that failed the last time the gate was tried in this
    /// round: since the task entered its phase or a human last answered it,
    /// the two points where the count of failed rounds starts again.
    pub fn failed_checks(&self) -> Option<String> {
        if self.failed_gates == 0 {
            return None;
        }
        self.history
            .iter()
            .rev()
            .take_while(|entry| entry.from == entry.to && entry.event != ANSWERED)
            .find(|entry| entry.event == GATE_FAILED)
            .and_then(|entry| entry.note.clone())
    }

    /// The task's branch, named after it, while the task has a worktree.
    pub fn branch(&self) -> Option<String> {
        self.phase.has_worktree().then(|| self.slug.to_string())
    }

    /// A task record may only be removed once nothing is in flight for it.
    pub fn ensure_removable(&self) -> Result<(), TaskError> {
        if self.phase.is_terminal() || self.phase == Phase::Backlog {
            Ok(())
        } else {
            Err(TaskError::IllegalMove {
                action: "remove",
                phase: self.phase,
            })
        }
    }

    /// Ok in the backlog; else `IllegalMove { action: "remove images
    /// from", phase }`.
    pub fn ensure_detachable(&self) -> Result<(), TaskError> {
        self.ensure_phase(Phase::Backlog, "remove images from")
    }

    /// Ok while the task waits on a human; else `IllegalMove { action:
    /// "attach images to", phase }`.
    pub fn ensure_attachable(&self) -> Result<(), TaskError> {
        if self.next_mover() == NextMover::Human {
            Ok(())
        } else {
            Err(TaskError::IllegalMove {
                action: "attach images to",
                phase: self.phase,
            })
        }
    }

    /// Whether the task waits on a human's answer.
    pub fn is_blocked(&self) -> bool {
        self.blocked.is_some()
    }

    pub fn ensure_blocked(&self) -> Result<(), TaskError> {
        match self.blocked {
            Some(_) => Ok(()),
            None => Err(TaskError::NotBlocked),
        }
    }

    /// Whether `advance` needs the phase's gate checked first.
    pub fn requires_gate(&self) -> bool {
        !self.is_blocked()
            && self
                .reported
                .as_ref()
                .is_some_and(|report| report.outcome.requires_gate())
    }

    /// The steps that are legal for this task right now: a human's, or in
    /// a phase where an agent works, the ones the agent ends with. Nothing
    /// starts the agent by hand: the server does, by itself.
    pub fn next_steps(&self) -> Vec<NextStep> {
        let slug = self.slug.clone();
        match (&self.blocked, self.phase, &self.reported) {
            (_, phase, _) if phase.is_terminal() => vec![],
            (Some(_), _, _) => vec![NextStep::Answer(slug)],
            (None, Phase::Backlog, _) => vec![NextStep::Plan(slug)],
            (None, Phase::Review, _) => self.review_steps(),
            (None, Phase::Merging, _) => vec![],
            (None, Phase::ReadyToBuild, _) => {
                vec![NextStep::Build(slug.clone()), NextStep::Feedback(slug)]
            }
            (None, _, Some(_)) => vec![NextStep::Advance(slug)],
            (None, phase, None) => {
                let comment = (phase == Phase::Revise).then(|| NextStep::Comment(slug.clone()));
                let reports =
                    reportable_outcomes(phase)
                        .into_iter()
                        .map(|outcome| NextStep::Report {
                            slug: slug.clone(),
                            phase,
                            outcome,
                        });
                comment.into_iter().chain(reports).collect()
            }
        }
    }

    /// Whether the task is blocked in verification, where findings may
    /// wait for a human's decision.
    pub fn awaits_finding_decisions(&self) -> bool {
        self.is_blocked() && self.phase == Phase::Verification
    }

    /// The answer that resumes a task blocked in verification because
    /// findings wait for a decision: it names each of them. None for any
    /// other task, or once none waits.
    pub fn decision_step(&self, findings: &[Finding]) -> Option<NextStep> {
        if !self.awaits_finding_decisions() {
            return None;
        }
        let waiting: Vec<FindingId> = findings
            .iter()
            .filter(|finding| finding.awaits_decision())
            .map(|finding| finding.id)
            .collect();
        (!waiting.is_empty()).then(|| NextStep::DecideFindings {
            slug: self.slug.clone(),
            findings: waiting,
        })
    }

    /// In review a person approves a human route, or changes the route.
    fn review_steps(&self) -> Vec<NextStep> {
        let slug = self.slug.clone();
        match self.route.as_ref().map(|route| route.kind) {
            Some(RouteKind::Human) => vec![
                NextStep::Approve(slug.clone()),
                NextStep::Route {
                    slug,
                    kind: RouteKind::Auto,
                },
            ],
            Some(RouteKind::Auto) | None => vec![NextStep::Route {
                slug,
                kind: RouteKind::Human,
            }],
        }
    }

    /// Ok in `phase`; else `IllegalMove { action, phase }`.
    pub fn ensure_phase(&self, phase: Phase, action: &'static str) -> Result<(), TaskError> {
        if self.phase == phase {
            Ok(())
        } else {
            Err(TaskError::IllegalMove {
                action,
                phase: self.phase,
            })
        }
    }

    /// Ok unless blocked; else `Blocked(<reason>)`.
    pub fn ensure_not_waiting(&self) -> Result<(), TaskError> {
        match &self.blocked {
            Some(reason) => Err(TaskError::Blocked(reason.clone())),
            None => Ok(()),
        }
    }

    /// Whether the task has ever been in building: a plan revised after
    /// that is a plan whose code already exists.
    fn was_built(&self) -> bool {
        self.history.iter().any(|entry| entry.to == Phase::Building)
    }

    /// A plan written again, after feedback or a plan gap, says so to
    /// whoever judges it and to whoever builds it: without it a second pass
    /// looks like a first.
    fn revised_plan_note(&self, to: Phase) -> Option<String> {
        match (self.phase, to, &self.note) {
            (Phase::Planning, Phase::ReadyToBuild, Some(note)) => {
                Some(format!("{PLAN_REVISED}{note}"))
            }
            _ => None,
        }
    }

    fn next_phase(&self, outcome: Outcome) -> Result<Phase, TaskError> {
        self.phase.after(outcome).ok_or(TaskError::InvalidOutcome {
            outcome,
            phase: self.phase,
        })
    }

    fn block(
        self,
        reason: Option<String>,
        human_wait: HumanWait,
        now: DateTime<Utc>,
    ) -> Result<Self, TaskError> {
        if !self.phase.accepts_needs_human() {
            return Err(TaskError::InvalidOutcome {
                outcome: Outcome::NeedsHuman,
                phase: self.phase,
            });
        }
        let reason = given(reason).ok_or(TaskError::MissingReason(Outcome::NeedsHuman))?;
        Ok(Self {
            reported: None,
            ..self
                .recorded_with(
                    Outcome::NeedsHuman.as_str(),
                    Some(reason.clone()),
                    HistoryDetails::Waiting { on: human_wait },
                    now,
                )
                .blocked_by(Some(reason))
        })
    }

    fn record_report(
        self,
        outcome: Outcome,
        note: Option<String>,
        risk: Option<RiskReport>,
        now: DateTime<Utc>,
    ) -> Result<Self, TaskError> {
        self.next_phase(outcome)?;
        let note = given(note);
        if outcome.requires_reason() && note.is_none() {
            return Err(TaskError::MissingReason(outcome));
        }
        Ok(Self {
            reported: Some(Report {
                outcome,
                note: note.clone(),
                risk,
            }),
            ..self.recorded(&format!("{REPORTED_PREFIX}{outcome}"), note, now)
        })
    }

    fn fail_gate(self, gate: &GateReport, now: DateTime<Utc>) -> Self {
        let phase = self.phase;
        let failed_gates = self.failed_gates + 1;
        let failures = gate.failures();
        let blocked = phase
            .round_cap()
            .filter(|cap| failed_gates > *cap)
            .map(|_| format!("round cap reached in {phase}; gate failed: {failures}"));
        Self {
            failed_gates,
            reported: None,
            ..self
                .recorded(GATE_FAILED, Some(failures), now)
                .blocked_by(blocked)
        }
    }

    /// Blocks the task when there is a reason, dropping its comment: what a
    /// human wrote for an earlier resume must not reach the next one.
    fn blocked_by(self, reason: Option<String>) -> Self {
        match reason {
            Some(reason) => Self {
                blocked: Some(reason),
                comment: None,
                ..self
            },
            None => Self {
                blocked: None,
                ..self
            },
        }
    }

    /// The risks reported so far, with the one of this round once its gate
    /// passed.
    fn reported_risks_with(
        &self,
        risk: Option<RiskReport>,
        now: DateTime<Utc>,
    ) -> Vec<ReportedRisk> {
        let phase = self.phase;
        let reported = risk.map(|risk| ReportedRisk {
            at: now,
            phase,
            risk,
        });
        [self.reported_risks.clone(), reported.into_iter().collect()].concat()
    }

    /// The latest move into a terminal phase, if the task is in one.
    fn closing_entry(&self) -> Option<&HistoryEntry> {
        if !self.phase.is_terminal() {
            return None;
        }
        self.history
            .iter()
            .filter(|entry| entry.from != entry.to && entry.to.is_terminal())
            .max_by_key(|entry| entry.at)
    }

    /// Moves to another phase, which starts with a clean slate.
    fn moved_to(self, to: Phase, event: &str, note: Option<String>, now: DateTime<Utc>) -> Self {
        let from = self.phase;
        Self {
            phase: to,
            blocked: None,
            failed_gates: 0,
            reported: None,
            note: note.clone(),
            comment: None,
            worktree_path: self.worktree_path.clone().filter(|_| to.has_worktree()),
            ..self.with_history(event, from, to, note, None, now)
        }
    }

    /// Records something that happened without leaving the phase.
    fn recorded(self, event: &str, note: Option<String>, now: DateTime<Utc>) -> Self {
        let phase = self.phase;
        self.with_history(event, phase, phase, note, None, now)
    }

    /// Records something that happened without leaving the phase, with
    /// what it means beyond its event.
    fn recorded_with(
        self,
        event: &str,
        note: Option<String>,
        details: HistoryDetails,
        now: DateTime<Utc>,
    ) -> Self {
        let phase = self.phase;
        self.with_history(event, phase, phase, note, Some(details), now)
    }

    fn with_history(
        self,
        event: &str,
        from: Phase,
        to: Phase,
        note: Option<String>,
        details: Option<HistoryDetails>,
        now: DateTime<Utc>,
    ) -> Self {
        let entry = HistoryEntry {
            details,
            at: now,
            event: event.to_string(),
            from,
            to,
            note,
        };
        Self {
            history: self.history.into_iter().chain(once(entry)).collect(),
            updated_at: now,
            ..self
        }
    }
}

fn given(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// Why the route is what it is: its reasons, or, for a person's `auto`,
/// that a person set it.
fn route_note(route: &Route) -> String {
    match (route.kind, route.set_by_person) {
        (RouteKind::Auto, true) => "set by a person".to_string(),
        _ => route
            .reasons
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; "),
    }
}

fn plan_gap_reason(note: Option<String>) -> String {
    note.map(|note| format!("plan gap: {note}"))
        .unwrap_or_else(|| "plan gap".to_string())
}

fn reportable_outcomes(phase: Phase) -> Vec<Outcome> {
    Outcome::ALL
        .into_iter()
        .filter(|outcome| match outcome {
            Outcome::NeedsHuman => phase.accepts_needs_human(),
            _ => phase.after(*outcome).is_some(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{now, task_in};

    #[test]
    fn it_should_allow_detaching_only_in_the_backlog() {
        let detached = [Phase::Backlog, Phase::Planning].map(|phase| {
            task_in(phase)
                .ensure_detachable()
                .map_err(|error| error.to_string())
        });

        assert_eq!(
            detached,
            [
                Ok(()),
                Err("cannot remove images from a task in planning".to_string())
            ]
        );
    }

    #[test]
    fn it_should_end_at_the_latest_move_into_closed_or_cancelled() {
        let earlier = now() - chrono::Duration::days(3);
        let later = now() - chrono::Duration::days(1);
        let mut task = ended("closed", Phase::Closed, later);
        task.history.insert(
            0,
            HistoryEntry {
                details: None,
                at: earlier,
                event: "cancelled".to_string(),
                from: Phase::Review,
                to: Phase::Cancelled,
                note: None,
            },
        );

        let endings: Vec<Option<Ending>> = [
            ended("cancelled", Phase::Cancelled, earlier),
            ended("pull request closed", Phase::Closed, earlier),
            ended("merged outside", Phase::Closed, earlier),
            task.clone(),
        ]
        .iter()
        .map(Task::ending)
        .collect();

        assert_eq!(
            (task.ended_at(), endings),
            (
                Some(later),
                vec![
                    Some(Ending::Cancelled),
                    Some(Ending::PullRequestClosed),
                    Some(Ending::Merged),
                    Some(Ending::Merged),
                ]
            )
        );
    }

    #[test]
    fn it_should_not_end_a_task_in_flight() {
        let task = task_in(Phase::Review);

        assert_eq!(
            (task.ended_at(), task.ending(), task.is_archived(now())),
            (None, None, false)
        );
    }

    #[test]
    fn it_should_archive_a_task_ended_before_the_last_seven_days_only() {
        let start = now();
        let archived = |at| ended("closed", Phase::Closed, at).is_archived(start);
        let board_start = start - chrono::Duration::days(6);

        assert_eq!(
            [
                archived(board_start - chrono::Duration::seconds(1)),
                archived(board_start),
                archived(start + chrono::Duration::hours(3)),
            ],
            [true, false, false]
        );
    }

    fn ended(event: &str, to: Phase, at: DateTime<Utc>) -> Task {
        let mut task = task_in(to);
        task.history.push(HistoryEntry {
            details: None,
            at,
            event: event.to_string(),
            from: Phase::Review,
            to,
            note: None,
        });
        task
    }
}
