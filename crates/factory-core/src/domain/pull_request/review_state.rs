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

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::domain::review_comment::comment_author::CommentAuthor;

    #[test]
    fn it_should_be_none_without_decisions() {
        assert_eq!(ReviewState::of(&[]), ReviewState::None);
    }

    #[test]
    fn it_should_be_approved_if_every_latest_decision_approves() {
        let decisions = [
            decision("alice", ReviewDecisionKind::ChangesRequested),
            decision("bob", ReviewDecisionKind::Approved),
            decision("alice", ReviewDecisionKind::Approved),
        ];

        assert_eq!(ReviewState::of(&decisions), ReviewState::Approved);
    }

    #[test]
    fn it_should_request_changes_if_any_latest_decision_requests_them() {
        let decisions = [
            decision("alice", ReviewDecisionKind::Approved),
            decision("bob", ReviewDecisionKind::Approved),
            decision("bob", ReviewDecisionKind::ChangesRequested),
        ];

        assert_eq!(ReviewState::of(&decisions), ReviewState::ChangesRequested);
    }

    fn decision(login: &str, kind: ReviewDecisionKind) -> ReviewDecision {
        ReviewDecision {
            author: CommentAuthor {
                login: login.to_string(),
                bot: false,
            },
            kind,
            commit: "3f2a1c0d".to_string(),
            at: Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap(),
        }
    }
}
