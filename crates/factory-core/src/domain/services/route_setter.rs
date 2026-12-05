use std::sync::Arc;

use super::route_decider::RouteDecider;
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::route::{Route, RouteBasis};
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct RouteSetter {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    decider: RouteDecider,
    clock: Arc<dyn Clock>,
}

impl RouteSetter {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        decider: RouteDecider,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            decider,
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
        let task = self.finder.find(slug)?;
        let pull_request = self.pull_requests.find(slug)?;
        let basis = RouteBasis {
            head: pull_request
                .as_ref()
                .map(|pull_request| pull_request.head.clone())
                .unwrap_or_default(),
            reports: task.reported_risks.len(),
        };
        let route = match kind {
            RouteKind::Human => Route::forced_human(task.route.as_ref(), reason, basis),
            RouteKind::Auto => return Ok(task),
        };
        let routed = task.with_route(route.clone(), self.clock.now());
        self.tasks.save(&routed)?;
        if let Some(pull_request) = pull_request.filter(|pull_request| pull_request.is_open()) {
            self.pull_requests.label(&pull_request, route.kind)?;
        }
        Ok(routed)
    }
}
