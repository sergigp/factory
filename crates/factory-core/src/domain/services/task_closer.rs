use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::pull_request::pull_request::PullRequest;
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
    /// Work that would be lost stops the close and nothing is removed: see
    /// `clean_up`.
    fn close(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
    /// Removes the worktree and branch of a task whose pull request is
    /// done. Work that would be lost removes nothing: `WorkWouldBeLost` on
    /// uncommitted files, `BranchPastPullRequest` when the branch is not at
    /// the pull request's head and may hold commits made after it.
    fn clean_up(&self, task: &Task, pull_request: &PullRequest) -> Result<(), TaskError>;
}

impl TaskCloserApi for TaskCloser {
    fn close(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let closed = self.finder.find(slug)?.close(self.clock.now())?;
        let pull_request = self.merged_pull_request(slug)?;
        self.clean_up(&closed, &pull_request)?;
        self.tasks.save(&closed)?;
        Ok(closed)
    }

    fn clean_up(&self, task: &Task, pull_request: &PullRequest) -> Result<(), TaskError> {
        self.ensure_nothing_lost(&task.slug, pull_request)?;
        Ok(self.worktrees.delete(&task.slug)?)
    }
}

impl TaskCloser {
    fn merged_pull_request(&self, slug: &TaskSlug) -> Result<PullRequest, TaskError> {
        match self.pull_requests.find(slug)? {
            Some(pull_request) if pull_request.is_merged() => Ok(pull_request),
            _ => Err(TaskError::PullRequestNotMerged(slug.clone())),
        }
    }

    fn ensure_nothing_lost(
        &self,
        slug: &TaskSlug,
        pull_request: &PullRequest,
    ) -> Result<(), TaskError> {
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = Worktree::for_task(slug, &config.base_branch);
        match self.worktrees.find(&worktree)? {
            Some(state) if !state.is_clean() => Err(TaskError::WorkWouldBeLost {
                files: state.uncommitted_files,
                remedy: CLOSE_REMEDY,
            }),
            Some(state) if state.head != pull_request.head => {
                Err(TaskError::BranchPastPullRequest {
                    branch_head: state.head,
                    pull_request_head: pull_request.head.clone(),
                })
            }
            _ => Ok(()),
        }
    }
}
