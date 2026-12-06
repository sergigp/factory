use serde::{Deserialize, Serialize};

use super::review_decision::ReviewDecision;
use super::review_decision_kind::ReviewDecisionKind;

/// What the reviewers decided, from each one's latest decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewState {
    None,
    Approved,
    ChangesRequested,
}

impl ReviewState {
    /// `ChangesRequested` if any reviewer's latest decision requests changes,
    /// else `Approved` if any approved, else `None`. `decisions` are oldest
    /// first.
    pub fn of(decisions: &[ReviewDecision]) -> Self {
        let mut latest: Vec<&ReviewDecision> = vec![];
        for decision in decisions {
            match latest
                .iter()
                .position(|kept| kept.author.login == decision.author.login)
            {
                Some(index) => latest[index] = decision,
                None => latest.push(decision),
            }
        }
        if latest
            .iter()
            .any(|decision| decision.kind == ReviewDecisionKind::ChangesRequested)
        {
            Self::ChangesRequested
        } else if latest.is_empty() {
            Self::None
        } else {
            Self::Approved
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Approved => "approved",
            Self::ChangesRequested => "changes-requested",
        }
    }
}
