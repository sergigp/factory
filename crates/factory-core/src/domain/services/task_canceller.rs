use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::task::errors::{CANCEL_REMEDY, TaskError};
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct TaskCanceller {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskCanceller {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            pull_requests,
            worktrees,
            clock,
        }
    }
}

pub trait TaskCancellerApi: Send + Sync {
    /// A human cancels a task from any phase that is not terminal. Its
    /// worktree is removed, then its open pull request is closed. The branch
    /// is kept, so committed work can be recovered. Uncommitted files would
    /// be lost with the worktree, so they stop the cancel unless
    /// `discard_work`. Every check and lookup comes before any change, so a
    /// failure up to the worktree's removal changes nothing; a failure to
    /// close the pull request leaves the task in its phase without a
    /// worktree, and cancelling again finishes it.
    fn cancel(&self, slug: &TaskSlug, discard_work: bool) -> Result<Task, TaskError>;
}

impl TaskCancellerApi for TaskCanceller {
    fn cancel(&self, slug: &TaskSlug, discard_work: bool) -> Result<Task, TaskError> {
        let task = self.finder.find(slug)?;
        let had_worktree = task.phase.has_worktree();
        let cancelled = task.cancel(self.clock.now())?;
        let cancelled = if had_worktree {
            self.leave_worktree(slug, discard_work, cancelled)?
        } else {
            cancelled
        };
        self.tasks.save(&cancelled)?;
        Ok(cancelled)
    }
}

impl TaskCanceller {
    /// Removes the worktree, then closes the open pull request; the task
    /// then shows it closed.
    fn leave_worktree(
        &self,
        slug: &TaskSlug,
        discard_work: bool,
        cancelled: Task,
    ) -> Result<Task, TaskError> {
        self.ensure_nothing_is_lost(slug, discard_work)?;
        let open_pull_request = self.open_pull_request(slug)?;
        self.worktrees.detach(slug)?;
        match open_pull_request {
            Some(pull_request) => {
                self.pull_requests.close(&pull_request)?;
                Ok(cancelled.with_pull_request_state(PullRequestState::Closed))
            }
            None => Ok(cancelled),
        }
    }

    fn ensure_nothing_is_lost(&self, slug: &TaskSlug, discard_work: bool) -> Result<(), TaskError> {
        if discard_work {
            return Ok(());
        }
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = Worktree::for_task(slug, &config.base_branch);
        match self.worktrees.find(&worktree)? {
            Some(state) if !state.is_clean() => Err(TaskError::WorkWouldBeLost {
                files: state.uncommitted_files,
                remedy: CANCEL_REMEDY,
            }),
            _ => Ok(()),
        }
    }

    fn open_pull_request(&self, slug: &TaskSlug) -> Result<Option<PullRequest>, TaskError> {
        Ok(self.pull_requests.find(slug)?.filter(PullRequest::is_open))
    }
}
