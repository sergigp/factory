use chrono::{DateTime, Utc};

use super::check_run::CheckRun;
use super::mergeability::Mergeability;
use super::posted_comment::PostedComment;
use super::pull_request::PullRequest;
use super::submitted_review::SubmittedReview;

/// Everything GitHub says about a task's pull request, as it says it:
/// `PullRequestReview::of` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestActivity {
    pub pull_request: PullRequest,
    pub head_committed_at: DateTime<Utc>,
    pub mergeability: Mergeability,
    /// Commits of the base branch the head does not have.
    pub behind_base: u32,
    pub files: Vec<String>,
    pub labels: Vec<String>,
    /// Each check of the head, in GitHub's order.
    pub checks: Vec<CheckRun>,
    /// Every review, in GitHub's order.
    pub reviews: Vec<SubmittedReview>,
    /// The inline comments, then the conversation ones, in GitHub's order.
    pub comments: Vec<PostedComment>,
}
