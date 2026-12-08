use std::sync::Arc;

use super::route_decider::{RouteDecider, RouteDeciderApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::task::errors::TaskError;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct RouteSetter {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    decider: RouteDecider,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl RouteSetter {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        decider: RouteDecider,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            decider,
            locks,
            clock,
        }
    }
}

pub trait RouteSetterApi: Send + Sync {
    /// A person sets the route of a task: `human` always, `auto` only when
    /// no rule keeps it human.
    fn set(
        &self,
        slug: &TaskSlug,
        kind: RouteKind,
        reason: Option<String>,
    ) -> Result<Task, TaskError>;
}

impl RouteSetterApi for RouteSetter {
    fn set(
        &self,
        slug: &TaskSlug,
        kind: RouteKind,
        reason: Option<String>,
    ) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        let pull_request = self.pull_requests.find(slug)?;
        let basis = RouteBasis {
            head: pull_request
                .as_ref()
                .map(|pull_request| pull_request.head.clone())
                .unwrap_or_default(),
            reports: task.reported_risks.len(),
            ..RouteBasis::default()
        };
        let route = match kind {
            RouteKind::Human => Route::forced_human(task.route.as_ref(), reason, basis),
            RouteKind::Auto => {
                let review = match &pull_request {
                    Some(_) => self.read_review(slug)?,
                    None => None,
                };
                self.decider.set_auto(&task, review.as_ref())?
            }
        };
        let routed = task.with_route(route.clone(), self.clock.now());
        self.tasks.save(&routed)?;
        if let Some(pull_request) = pull_request.filter(|pull_request| pull_request.is_open()) {
            self.pull_requests.label(&pull_request, route.kind)?;
        }
        Ok(routed)
    }
}

impl RouteSetter {
    /// What GitHub says of the task's pull request, the project's bots
    /// counted as bots.
    fn read_review(&self, slug: &TaskSlug) -> Result<Option<PullRequestReview>, TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        Ok((self.pull_requests.find_activity(slug)?)
            .map(|activity| PullRequestReview::of(activity, &config.review.bots)))
    }
}
