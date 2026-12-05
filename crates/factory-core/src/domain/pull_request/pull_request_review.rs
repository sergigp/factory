use chrono::{DateTime, Utc};

use super::approval::Approval;
use super::checks_state::ChecksState;
use super::mergeability::Mergeability;
use super::pull_request::PullRequest;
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
    pub approvals: Vec<Approval>,
    /// Observed: no outcome, round or `from_factory`.
    pub comments: Vec<ReviewComment>,
}
