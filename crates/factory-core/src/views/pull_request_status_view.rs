use serde::{Deserialize, Serialize};

use crate::domain::pull_request::ci_check::CiCheck;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestStatusView {
    pub state: String,
    pub review: String,
    pub up_to_date: bool,
    pub checks: Vec<CiCheckView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CiCheckView {
    pub name: String,
    pub result: String,
}

impl From<PullRequestStatus> for PullRequestStatusView {
    fn from(status: PullRequestStatus) -> Self {
        Self {
            state: match status.state {
                PullRequestState::Open => "open",
                PullRequestState::Merged => "merged",
                PullRequestState::Closed => "closed",
            }
            .to_string(),
            review: status.review.as_str().to_string(),
            up_to_date: status.up_to_date,
            checks: status.checks.into_iter().map(CiCheckView::from).collect(),
        }
    }
}

impl From<CiCheck> for CiCheckView {
    fn from(check: CiCheck) -> Self {
        Self {
            name: check.name,
            result: check.result.as_str().to_string(),
        }
    }
}
