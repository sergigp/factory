use anyhow::{Context, bail};
use serde::Deserialize;

use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::factory_paths::FactoryPaths;
use crate::infrastructure::shared::process;

/// What `gh` says when a branch simply has no pull request.
const NO_PULL_REQUEST: [&str; 2] = ["no pull requests found", "no git remotes found"];

pub trait PullRequestRepository: Send + Sync {
    /// The pull request of the task's branch.
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>>;
    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()>;
}

/// Talks to GitHub through the `gh` CLI, which carries the user's own login.
pub struct GithubPullRequestRepository {
    paths: FactoryPaths,
}

#[derive(Deserialize)]
struct PullRequestRow {
    url: String,
    state: String,
}

impl GithubPullRequestRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl PullRequestRepository for GithubPullRequestRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>> {
        let output = process::run(
            "gh",
            &["pr", "view", slug.as_str(), "--json", "url,state"],
            self.paths.root(),
        )?;
        if output.success {
            return row_to_pull_request(&output.stdout).map(Some);
        }
        if NO_PULL_REQUEST
            .iter()
            .any(|reason| output.stderr.contains(reason))
        {
            return Ok(None);
        }
        bail!("`gh pr view {slug}` failed: {}", output.stderr.trim())
    }

    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()> {
        let output = process::run("gh", &["pr", "close", &pull_request.url], self.paths.root())?;
        if !output.success {
            bail!(
                "`gh pr close {}` failed: {}",
                pull_request.url,
                output.stderr.trim()
            );
        }
        Ok(())
    }
}

fn row_to_pull_request(json: &str) -> anyhow::Result<PullRequest> {
    let row: PullRequestRow =
        serde_json::from_str(json).context("could not parse the output of `gh pr view`")?;
    let state = match row.state.as_str() {
        "OPEN" => PullRequestState::Open,
        "MERGED" => PullRequestState::Merged,
        "CLOSED" => PullRequestState::Closed,
        other => bail!("unknown pull request state '{other}'"),
    };
    Ok(PullRequest {
        url: row.url,
        state,
    })
}

#[cfg(any(test, feature = "test-support"))]
pub struct FakePullRequestRepository {
    pull_requests: std::sync::Mutex<Vec<(TaskSlug, PullRequest)>>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakePullRequestRepository {
    pub fn empty() -> Self {
        Self {
            pull_requests: std::sync::Mutex::new(vec![]),
        }
    }

    pub fn with(slug: &TaskSlug, pull_request: PullRequest) -> Self {
        Self {
            pull_requests: std::sync::Mutex::new(vec![(slug.clone(), pull_request)]),
        }
    }

    pub fn list(&self) -> Vec<PullRequest> {
        self.pull_requests
            .lock()
            .unwrap()
            .iter()
            .map(|(_, pull_request)| pull_request.clone())
            .collect()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl PullRequestRepository for FakePullRequestRepository {
    fn find(&self, slug: &TaskSlug) -> anyhow::Result<Option<PullRequest>> {
        Ok(self
            .pull_requests
            .lock()
            .unwrap()
            .iter()
            .find(|(owner, _)| owner == slug)
            .map(|(_, pull_request)| pull_request.clone()))
    }

    fn close(&self, pull_request: &PullRequest) -> anyhow::Result<()> {
        self.pull_requests
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|(_, stored)| stored.url == pull_request.url)
            .for_each(|(_, stored)| stored.state = PullRequestState::Closed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_map_every_pull_request_state() {
        let states: Vec<PullRequestState> = ["OPEN", "MERGED", "CLOSED"]
            .iter()
            .map(|state| {
                row_to_pull_request(&format!(
                    r#"{{"url":"https://example.test/pr/1","state":"{state}"}}"#
                ))
                .unwrap()
                .state
            })
            .collect();

        assert_eq!(
            states,
            vec![
                PullRequestState::Open,
                PullRequestState::Merged,
                PullRequestState::Closed
            ]
        );
    }

    #[test]
    fn it_should_fail_if_state_is_unknown() {
        assert_eq!(
            row_to_pull_request(r#"{"url":"https://example.test/pr/1","state":"DRAFT"}"#)
                .map_err(|error| error.to_string()),
            Err("unknown pull request state 'DRAFT'".to_string())
        );
    }
}
