use super::pull_request_state::PullRequestState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    pub url: String,
    pub state: PullRequestState,
}

impl PullRequest {
    pub fn is_open(&self) -> bool {
        self.state == PullRequestState::Open
    }

    pub fn is_merged(&self) -> bool {
        self.state == PullRequestState::Merged
    }
}
