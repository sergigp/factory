use serde::{Deserialize, Serialize};

use super::category::Category;
use super::decision::Decision;
use super::errors::FindingError;
use super::finding_draft::FindingDraft;
use super::finding_id::FindingId;
use super::finding_status::FindingStatus;
use super::severity::Severity;
use crate::domain::shared::errors::ValidationError;
use crate::domain::task::phase::Phase;

/// Something verification found in a task's implementation, and what became
/// of it. Every change of status is a transition here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: FindingId,
    pub severity: Severity,
    pub category: Category,
    /// File and line.
    pub location: String,
    pub summary: String,
    pub status: FindingStatus,
    /// What fixing it would put at risk. Present when a human must decide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<String>,
    /// What the agent would do. Present when a human must decide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<Decision>,
    /// Whether the finding ever waited for a human's decision.
    #[serde(default)]
    pub asked_human: bool,
}

impl Finding {
    /// An agent records what it found. Which status a finding gets is the
    /// playbook's decision, except to-fix and to-amend, which only a
    /// human's decision gives. A finding left for a human must say what is at stake.
    pub fn record(id: FindingId, draft: FindingDraft) -> Result<Self, FindingError> {
        let risk = given(draft.risk);
        match draft.status {
            status @ (FindingStatus::ToFix | FindingStatus::ToAmend) => {
                return Err(FindingError::RecordedAsToFix(status));
            }
            FindingStatus::NeedsDecision if risk.is_none() || draft.recommendation.is_none() => {
                return Err(FindingError::MissingAssessment);
            }
            _ => {}
        }
        Ok(Self {
            id,
            severity: draft.severity,
            category: draft.category,
            location: required(draft.location, "location")?,
            summary: required(draft.summary, "summary")?,
            status: draft.status,
            risk,
            recommendation: draft.recommendation,
            asked_human: draft.status == FindingStatus::NeedsDecision,
        })
    }

    /// Findings are recorded while a task is being verified or revised.
    pub fn ensure_phase(phase: Phase) -> Result<(), FindingError> {
        if matches!(phase, Phase::Verification | Phase::Revise) {
            Ok(())
        } else {
            Err(FindingError::NotInVerification(phase))
        }
    }

    /// Whether the decision may be taken on a finding of a task in `phase`.
    /// Once a pull request exists, a task never goes back to planning.
    pub fn ensure_decidable(decision: Decision, phase: Phase) -> Result<(), FindingError> {
        match (decision, phase) {
            (Decision::Plan, Phase::Review | Phase::Revise) => {
                Err(FindingError::PlanNotAllowed(phase))
            }
            (Decision::Amend, Phase::Review | Phase::Revise) => {
                Err(FindingError::AmendNotAllowed(phase))
            }
            _ => Ok(()),
        }
    }

    /// The finding with that id among a task's findings.
    pub fn find_in(findings: &[Finding], id: FindingId) -> Result<Self, FindingError> {
        findings
            .iter()
            .find(|finding| finding.id == id)
            .cloned()
            .ok_or(FindingError::NotFound(id))
    }

    /// A human decides a finding that was left for them, or overrules one
    /// the agent chose to leave: fix it, which hands it back to the agent;
    /// leave it, which closes it; say the plan is to be corrected in place,
    /// which hands it back to the agent too; or say the scope must change,
    /// which makes it a plan gap.
    pub fn decide(self, decision: Decision) -> Result<Self, FindingError> {
        let status = match (self.status, decision) {
            (FindingStatus::NeedsDecision | FindingStatus::Left, Decision::Fix) => {
                FindingStatus::ToFix
            }
            (FindingStatus::NeedsDecision | FindingStatus::Left, Decision::Plan) => {
                FindingStatus::PlanGap
            }
            (FindingStatus::NeedsDecision | FindingStatus::Left, Decision::Amend) => {
                FindingStatus::ToAmend
            }
            (FindingStatus::NeedsDecision, Decision::Leave) => FindingStatus::Left,
            _ => {
                return Err(FindingError::NothingToDecide {
                    id: self.id,
                    status: self.status,
                });
            }
        };
        Ok(Self { status, ..self })
    }

    /// The agent did the fix or the amendment a human decided on, or found that the revised
    /// plan closes a plan gap.
    pub fn mark_fixed(self) -> Result<Self, FindingError> {
        if !matches!(
            self.status,
            FindingStatus::ToFix | FindingStatus::ToAmend | FindingStatus::PlanGap
        ) {
            return Err(FindingError::NotToFix {
                id: self.id,
                status: self.status,
            });
        }
        Ok(Self {
            status: FindingStatus::Fixed,
            ..self
        })
    }

    pub fn is_open(&self) -> bool {
        self.status.is_open()
    }

    pub fn awaits_decision(&self) -> bool {
        self.status == FindingStatus::NeedsDecision
    }
}

fn given(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn required(text: String, field: &str) -> Result<String, ValidationError> {
    given(Some(text)).ok_or_else(|| ValidationError(format!("a finding's {field} cannot be empty")))
}
