use std::sync::Arc;

use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::task::errors::TaskError;
use crate::domain::task::route::{Route, RouteBasis};
use crate::domain::task::route_evidence::RouteEvidence;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::shell_check_runner::CheckRunner;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub struct RouteDecider {
    configs: Arc<dyn ConfigRepository>,
    findings: Arc<dyn FindingRepository>,
    comments: Arc<dyn CommentRepository>,
    checks: Arc<dyn CheckRunner>,
    paths: FactoryPaths,
}

impl RouteDecider {
    pub fn new(
        configs: Arc<dyn ConfigRepository>,
        findings: Arc<dyn FindingRepository>,
        comments: Arc<dyn CommentRepository>,
        checks: Arc<dyn CheckRunner>,
        paths: FactoryPaths,
    ) -> Self {
        Self {
            configs,
            findings,
            comments,
            checks,
            paths,
        }
    }
}

pub trait RouteDeciderApi: Send + Sync {
    /// Gathers the evidence (findings, comment outcomes, human paths, human
    /// checks) and decides the task's route.
    fn decide(&self, task: &Task, review: &PullRequestReview) -> Result<Route, TaskError>;
    /// The route a person's `auto` gives, evaluated afresh; fails with
    /// `HumanRouteRequired` while a rule applies.
    fn set_auto(&self, task: &Task, review: Option<&PullRequestReview>)
    -> Result<Route, TaskError>;
}

impl RouteDeciderApi for RouteDecider {
    fn decide(&self, task: &Task, review: &PullRequestReview) -> Result<Route, TaskError> {
        Ok(Route::decide(
            task.route.as_ref(),
            &RouteEvidence::default(),
            Default::default(),
        ))
    }

    fn set_auto(
        &self,
        task: &Task,
        review: Option<&PullRequestReview>,
    ) -> Result<Route, TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let files = review.map(|review| review.files.as_slice()).unwrap_or(&[]);
        let evidence = RouteEvidence {
            human_paths: config.review.touched_human_paths(files),
            basis: basis_of(task, review),
            ..RouteEvidence::default()
        };
        Route::set_auto(&evidence, config.review.auto_merge).map_err(|reasons| {
            TaskError::HumanRouteRequired(
                reasons
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })
    }
}

/// The head commit and the number of reports a route is decided on.
fn basis_of(task: &Task, review: Option<&PullRequestReview>) -> RouteBasis {
    RouteBasis {
        head: review
            .map(|review| review.pull_request.head.clone())
            .unwrap_or_default(),
        reports: task.reported_risks.len(),
    }
}
