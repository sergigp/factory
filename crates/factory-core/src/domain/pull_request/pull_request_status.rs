use serde::{Deserialize, Serialize};

use super::ci_check::CiCheck;
use super::pull_request_review::PullRequestReview;
use super::pull_request_state::PullRequestState;
use super::review_state::ReviewState;

/// A pull request as the last watch read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestStatus {
    pub state: PullRequestState,
    pub review: ReviewState,
    /// The branch has every commit of its base.
    pub up_to_date: bool,
    pub checks: Vec<CiCheck>,
}

impl PullRequestStatus {
    pub fn of(review: &PullRequestReview) -> Self {
        Self {
            state: review.pull_request.state,
            review: ReviewState::of(&review.decisions),
            up_to_date: review.behind_base == 0,
            checks: review.check_runs.clone(),
        }
    }

    /// The same pull request, now in `state`: the factory merged or closed
    /// it itself, after the watch read it.
    pub fn in_state(self, state: PullRequestState) -> Self {
        Self { state, ..self }
    }
}
