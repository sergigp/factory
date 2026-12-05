use super::pull_request_review::PullRequestReview;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::task::Task;

/// What a watch does with a task in review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewVerdict {
    Merged,
    Closed,
    Revise(Vec<ReviseReason>),
    /// Behind its base branch and nothing else: the factory rebases it.
    Behind,
    Ready {
        approved_by: Option<String>,
    },
    Waiting(ReviewWait),
}

impl ReviewVerdict {
    /// Pure: what the watch does with a task in review. `comments` are the
    /// stored ones, merged with the observed.
    pub fn of(
        task: &Task,
        review: &PullRequestReview,
        comments: &[ReviewComment],
    ) -> ReviewVerdict {
        ReviewVerdict::Waiting(ReviewWait::Checks)
    }
}
