use std::sync::Arc;

use anyhow::anyhow;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::review_comment::review_comment::APPROVE;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskApprover {
    finder: TaskFinder,
    pull_requests: Arc<dyn PullRequestRepository>,
    locks: Arc<dyn TaskLockRepository>,
}

impl TaskApprover {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        locks: Arc<dyn TaskLockRepository>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            pull_requests,
            locks,
        }
    }
}

pub trait TaskApproverApi: Send + Sync {
    /// Posts `/approve` on the pull request of a task in review.
    fn approve(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskApproverApi for TaskApprover {
    fn approve(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let task = self.finder.find(slug)?;
        if task.phase != Phase::Review {
            return Err(TaskError::IllegalMove {
                action: "approve",
                phase: task.phase,
            });
        }
        let pull_request = self
            .pull_requests
            .find(slug)?
            .ok_or_else(|| anyhow!("task '{slug}' has no pull request"))?;
        self.pull_requests.comment(&pull_request, APPROVE)?;
        Ok(task)
    }
}
