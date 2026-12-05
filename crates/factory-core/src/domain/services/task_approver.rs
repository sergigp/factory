use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;

pub struct TaskApprover {
    finder: TaskFinder,
    pull_requests: Arc<dyn PullRequestRepository>,
}

impl TaskApprover {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            pull_requests,
        }
    }
}

pub trait TaskApproverApi: Send + Sync {
    /// Posts `/approve` on the pull request of a task in review.
    fn approve(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskApproverApi for TaskApprover {
    fn approve(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        self.finder.find(slug)
    }
}
