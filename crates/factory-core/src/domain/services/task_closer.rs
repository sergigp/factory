use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::{CLOSE_REMEDY, TaskError};
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskCloser {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskCloser {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            worktrees,
            locks,
            clock,
        }
    }
}

pub trait TaskCloserApi: Send + Sync {
    /// A human closes a task in review or merging once its pull request is
    /// merged: the
    /// worktree and the branch have nothing left to do and are removed.
    /// Uncommitted files in the worktree would be lost, so they stop the
    /// close and nothing is removed.
    fn close(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
    /// Removes the worktree and branch of a task whose pull request is
    /// done; `WorkWouldBeLost` on uncommitted files.
    fn clean_up(&self, task: &Task) -> Result<(), TaskError>;
}

impl TaskCloserApi for TaskCloser {
    fn close(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let closed = self.finder.find(slug)?.close(self.clock.now())?;
        self.ensure_merged(slug)?;
        self.clean_up(&closed)?;
        self.tasks.save(&closed)?;
        Ok(closed)
    }

    fn clean_up(&self, task: &Task) -> Result<(), TaskError> {
        self.ensure_clean(&task.slug)?;
        Ok(self.worktrees.delete(&task.slug)?)
    }
}

impl TaskCloser {
    fn ensure_merged(&self, slug: &TaskSlug) -> Result<(), TaskError> {
        match self.pull_requests.find(slug)? {
            Some(pull_request) if pull_request.is_merged() => Ok(()),
            _ => Err(TaskError::PullRequestNotMerged(slug.clone())),
        }
    }

    fn ensure_clean(&self, slug: &TaskSlug) -> Result<(), TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = Worktree::for_task(slug, &config.base_branch);
        match self.worktrees.find(&worktree)? {
            Some(state) if !state.is_clean() => Err(TaskError::WorkWouldBeLost {
                files: state.uncommitted_files,
                remedy: CLOSE_REMEDY,
            }),
            _ => Ok(()),
        }
    }
}
