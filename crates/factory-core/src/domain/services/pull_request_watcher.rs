use std::sync::Arc;

use super::route_decider::RouteDecider;
use super::task_closer::TaskCloser;
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLocks;

pub struct PullRequestWatcher {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    comments: Arc<dyn CommentRepository>,
    decider: RouteDecider,
    closer: TaskCloser,
    locks: TaskLocks,
    clock: Arc<dyn Clock>,
}

impl PullRequestWatcher {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        comments: Arc<dyn CommentRepository>,
        decider: RouteDecider,
        closer: TaskCloser,
        locks: TaskLocks,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            worktrees,
            comments,
            decider,
            closer,
            locks,
            clock,
        }
    }
}

pub trait PullRequestWatcherApi: Send + Sync {
    /// Reads the pull request of a task in review or merging and acts on
    /// it; returns the task as saved.
    fn watch(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl PullRequestWatcherApi for PullRequestWatcher {
    fn watch(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        self.finder.find(slug)
    }
}
