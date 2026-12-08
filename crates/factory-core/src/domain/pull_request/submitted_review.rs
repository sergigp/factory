use chrono::{DateTime, Utc};

use super::account::Account;
use super::review_decision::ReviewDecision;
use super::review_decision_kind::ReviewDecisionKind;
use super::submitted_review_state::SubmittedReviewState;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::review_comment::ReviewComment;

/// A review of a pull request as GitHub reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmittedReview {
    /// The id its summary has as a comment: `v<n>`.
    pub id: CommentId,
    pub author: Account,
    pub state: SubmittedReviewState,
    pub body: String,
    /// None while the review is pending, or once its commit is gone.
    pub commit: Option<String>,
    /// None while the review is pending, not submitted yet.
    pub submitted_at: Option<DateTime<Utc>>,
}

impl SubmittedReview {
    /// The decision of an approval or a change request, once submitted.
    pub fn decision(&self, bots: &[String]) -> Option<ReviewDecision> {
        let kind = match self.state {
            SubmittedReviewState::Approved => ReviewDecisionKind::Approved,
            SubmittedReviewState::ChangesRequested => ReviewDecisionKind::ChangesRequested,
            SubmittedReviewState::Commented | SubmittedReviewState::Other => return None,
        };
        Some(ReviewDecision {
            author: self.author.author(bots),
            kind,
            commit: self.commit.clone().unwrap_or_default(),
            at: self.submitted_at?,
        })
    }

    /// The summary of a review that says something, as a comment: a
    /// change request, or a comment review with a body. An approval says
    /// nothing to revise.
    pub fn summary(&self, bots: &[String]) -> Option<ReviewComment> {
        let says_something = match self.state {
            SubmittedReviewState::ChangesRequested => true,
            SubmittedReviewState::Commented => !self.body.trim().is_empty(),
            SubmittedReviewState::Approved | SubmittedReviewState::Other => false,
        };
        says_something.then(|| ReviewComment {
            id: self.id.clone(),
            author: self.author.author(bots),
            path: None,
            line: None,
            body: self.body.clone(),
            created_at: self.submitted_at.unwrap_or_default(),
            from_factory: false,
            round: None,
            outcome: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::domain::review_comment::comment_author::CommentAuthor;

    #[test]
    fn it_should_decide_only_for_an_approval_or_a_change_request() {
        let decisions = [
            SubmittedReviewState::Approved,
            SubmittedReviewState::ChangesRequested,
            SubmittedReviewState::Commented,
            SubmittedReviewState::Other,
        ]
        .map(|state| review(state, "split this up").decision(&[]));

        assert_eq!(
            decisions,
            [
                Some(decision(ReviewDecisionKind::Approved, false)),
                Some(decision(ReviewDecisionKind::ChangesRequested, false)),
                None,
                None,
            ]
        );
    }

    #[test]
    fn it_should_decide_nothing_if_not_submitted() {
        let pending = SubmittedReview {
            submitted_at: None,
            ..review(SubmittedReviewState::Approved, "")
        };

        assert_eq!(pending.decision(&[]), None);
    }

    #[test]
    fn it_should_decide_for_no_commit_if_its_commit_is_gone() {
        let gone = SubmittedReview {
            commit: None,
            ..review(SubmittedReviewState::Approved, "")
        };

        assert_eq!(
            gone.decision(&[]),
            Some(ReviewDecision {
                commit: String::new(),
                ..decision(ReviewDecisionKind::Approved, false)
            })
        );
    }

    #[test]
    fn it_should_decide_as_a_bot_if_the_project_lists_the_author() {
        let review = review(SubmittedReviewState::Approved, "");

        assert_eq!(
            review.decision(&["alice".to_string()]),
            Some(decision(ReviewDecisionKind::Approved, true))
        );
    }

    #[test]
    fn it_should_summarise_a_change_request_and_a_comment_review_that_says_something() {
        let summaries = [
            (SubmittedReviewState::ChangesRequested, ""),
            (SubmittedReviewState::Commented, "nit"),
            (SubmittedReviewState::Commented, "  \n"),
            (SubmittedReviewState::Approved, "LGTM"),
            (SubmittedReviewState::Other, "old"),
        ]
        .map(|(state, body)| review(state, body).summary(&[]).map(|summary| summary.body));

        assert_eq!(
            summaries,
            [
                Some(String::new()),
                Some("nit".to_string()),
                None,
                None,
                None
            ]
        );
    }

    #[test]
    fn it_should_summarise_a_review_as_an_observed_comment() {
        let review = review(SubmittedReviewState::ChangesRequested, "split this up");

        assert_eq!(
            review.summary(&["alice".to_string()]),
            Some(ReviewComment {
                id: CommentId::new("v31").unwrap(),
                author: CommentAuthor {
                    login: "alice".to_string(),
                    bot: true,
                },
                path: None,
                line: None,
                body: "split this up".to_string(),
                created_at: at(),
                from_factory: false,
                round: None,
                outcome: None,
            })
        );
    }

    fn review(state: SubmittedReviewState, body: &str) -> SubmittedReview {
        SubmittedReview {
            id: CommentId::new("v31").unwrap(),
            author: Account {
                login: "alice".to_string(),
                bot: false,
            },
            state,
            body: body.to_string(),
            commit: Some("3f2a1c0d".to_string()),
            submitted_at: Some(at()),
        }
    }

    fn decision(kind: ReviewDecisionKind, bot: bool) -> ReviewDecision {
        ReviewDecision {
            author: CommentAuthor {
                login: "alice".to_string(),
                bot,
            },
            kind,
            commit: "3f2a1c0d".to_string(),
            at: at(),
        }
    }

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap()
    }
}
