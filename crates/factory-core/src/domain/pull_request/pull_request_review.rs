use chrono::{DateTime, Utc};

use super::checks_state::ChecksState;
use super::ci_check::CiCheck;
use super::mergeability::Mergeability;
use super::pull_request::PullRequest;
use super::pull_request_activity::PullRequestActivity;
use super::review_decision::ReviewDecision;
use crate::domain::review_comment::review_comment::ReviewComment;

/// Everything a watch reads about a task's pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestReview {
    pub pull_request: PullRequest,
    pub head_committed_at: DateTime<Utc>,
    pub mergeability: Mergeability,
    /// Commits of the base branch the head does not have.
    pub behind_base: u32,
    pub checks: ChecksState,
    pub files: Vec<String>,
    pub labels: Vec<String>,
    /// Every `APPROVED` or `CHANGES_REQUESTED` review, oldest first.
    pub decisions: Vec<ReviewDecision>,
    /// Observed: no outcome, round or `from_factory`.
    pub comments: Vec<ReviewComment>,
    /// Each check of the head, in GitHub's order.
    pub check_runs: Vec<CiCheck>,
}

impl PullRequestReview {
    /// What a watch reads of `activity`, the accounts in `bots` counted
    /// as bots besides those GitHub or their login mark as such.
    pub fn of(activity: PullRequestActivity, bots: &[String]) -> Self {
        Self {
            checks: ChecksState::of(&activity.checks),
            check_runs: activity.checks.iter().map(CiCheck::of).collect(),
            decisions: decisions_of(&activity, bots),
            comments: comments_of(&activity, bots),
            pull_request: activity.pull_request,
            head_committed_at: activity.head_committed_at,
            mergeability: activity.mergeability,
            behind_base: activity.behind_base,
            files: activity.files,
            labels: activity.labels,
        }
    }
}

/// The approvals and change requests submitted, oldest first.
fn decisions_of(activity: &PullRequestActivity, bots: &[String]) -> Vec<ReviewDecision> {
    let mut decisions: Vec<ReviewDecision> = (activity.reviews.iter())
        .filter_map(|review| review.decision(bots))
        .collect();
    decisions.sort_by_key(|decision| decision.at);
    decisions
}

/// Every comment, oldest first: the summaries of the reviews that say
/// something, then the inline and conversation comments.
fn comments_of(activity: &PullRequestActivity, bots: &[String]) -> Vec<ReviewComment> {
    let summaries = (activity.reviews.iter()).filter_map(|review| review.summary(bots));
    let posted = (activity.comments.iter()).map(|comment| comment.observed(bots));
    let mut comments: Vec<ReviewComment> = summaries.chain(posted).collect();
    comments.sort_by_key(|comment| comment.created_at);
    comments
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::domain::pull_request::account::Account;
    use crate::domain::pull_request::check_conclusion::CheckConclusion;
    use crate::domain::pull_request::check_result::CheckResult;
    use crate::domain::pull_request::check_run::CheckRun;
    use crate::domain::pull_request::check_status::CheckStatus;
    use crate::domain::pull_request::posted_comment::PostedComment;
    use crate::domain::pull_request::pull_request_state::PullRequestState;
    use crate::domain::pull_request::review_decision_kind::ReviewDecisionKind;
    use crate::domain::pull_request::submitted_review::SubmittedReview;
    use crate::domain::pull_request::submitted_review_state::SubmittedReviewState;
    use crate::domain::review_comment::comment_author::CommentAuthor;
    use crate::domain::review_comment::comment_id::CommentId;

    #[test]
    fn it_should_read_the_activity_of_a_pull_request() {
        let activity = PullRequestActivity {
            pull_request: PullRequest {
                url: "https://example.test/pr/1".to_string(),
                state: PullRequestState::Open,
                head: "3f2a1c0d".to_string(),
            },
            head_committed_at: at(10, 0),
            mergeability: Mergeability::Mergeable,
            behind_base: 2,
            files: vec!["src/todo.rs".to_string()],
            labels: vec!["route:auto".to_string()],
            checks: vec![
                CheckRun {
                    name: "lint".to_string(),
                    status: Some(CheckStatus::Completed),
                    conclusion: Some(CheckConclusion::Failure),
                },
                CheckRun {
                    name: "test".to_string(),
                    status: Some(CheckStatus::Pending),
                    conclusion: None,
                },
            ],
            reviews: vec![
                review(
                    "v30",
                    "alice",
                    SubmittedReviewState::Approved,
                    "",
                    at(12, 0),
                ),
                review(
                    "v31",
                    "alice",
                    SubmittedReviewState::ChangesRequested,
                    "split this up",
                    at(11, 0),
                ),
                review(
                    "v32",
                    "bob",
                    SubmittedReviewState::Commented,
                    "",
                    at(11, 10),
                ),
            ],
            comments: vec![
                PostedComment {
                    id: CommentId::new("r12").unwrap(),
                    author: account("alice"),
                    path: Some("src/todo.rs".to_string()),
                    line: Some(42),
                    body: "rename this".to_string(),
                    created_at: at(11, 30),
                },
                PostedComment {
                    id: CommentId::new("c7").unwrap(),
                    author: account("coderabbit"),
                    path: None,
                    line: None,
                    body: "LGTM".to_string(),
                    created_at: at(10, 45),
                },
            ],
        };

        let review = PullRequestReview::of(activity, &["coderabbit".to_string()]);

        assert_eq!(
            review,
            PullRequestReview {
                pull_request: PullRequest {
                    url: "https://example.test/pr/1".to_string(),
                    state: PullRequestState::Open,
                    head: "3f2a1c0d".to_string(),
                },
                head_committed_at: at(10, 0),
                mergeability: Mergeability::Mergeable,
                behind_base: 2,
                checks: ChecksState::Failed(vec!["lint".to_string()]),
                files: vec!["src/todo.rs".to_string()],
                labels: vec!["route:auto".to_string()],
                decisions: vec![
                    ReviewDecision {
                        author: author("alice", false),
                        kind: ReviewDecisionKind::ChangesRequested,
                        commit: "3f2a1c0d".to_string(),
                        at: at(11, 0),
                    },
                    ReviewDecision {
                        author: author("alice", false),
                        kind: ReviewDecisionKind::Approved,
                        commit: "3f2a1c0d".to_string(),
                        at: at(12, 0),
                    },
                ],
                comments: vec![
                    ReviewComment {
                        id: CommentId::new("c7").unwrap(),
                        author: author("coderabbit", true),
                        path: None,
                        line: None,
                        body: "LGTM".to_string(),
                        created_at: at(10, 45),
                        from_factory: false,
                        round: None,
                        outcome: None,
                    },
                    ReviewComment {
                        id: CommentId::new("v31").unwrap(),
                        author: author("alice", false),
                        path: None,
                        line: None,
                        body: "split this up".to_string(),
                        created_at: at(11, 0),
                        from_factory: false,
                        round: None,
                        outcome: None,
                    },
                    ReviewComment {
                        id: CommentId::new("r12").unwrap(),
                        author: author("alice", false),
                        path: Some("src/todo.rs".to_string()),
                        line: Some(42),
                        body: "rename this".to_string(),
                        created_at: at(11, 30),
                        from_factory: false,
                        round: None,
                        outcome: None,
                    },
                ],
                check_runs: vec![
                    CiCheck {
                        name: "lint".to_string(),
                        result: CheckResult::Failed,
                    },
                    CiCheck {
                        name: "test".to_string(),
                        result: CheckResult::Pending,
                    },
                ],
            }
        );
    }

    fn review(
        id: &str,
        login: &str,
        state: SubmittedReviewState,
        body: &str,
        submitted_at: DateTime<Utc>,
    ) -> SubmittedReview {
        SubmittedReview {
            id: CommentId::new(id).unwrap(),
            author: account(login),
            state,
            body: body.to_string(),
            commit: Some("3f2a1c0d".to_string()),
            submitted_at: Some(submitted_at),
        }
    }

    fn account(login: &str) -> Account {
        Account {
            login: login.to_string(),
            bot: false,
        }
    }

    fn author(login: &str, bot: bool) -> CommentAuthor {
        CommentAuthor {
            login: login.to_string(),
            bot,
        }
    }

    fn at(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 1, hour, minute, 0).unwrap()
    }
}
