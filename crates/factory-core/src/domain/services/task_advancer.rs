use std::sync::Arc;

use super::gate_checker::{GateChecker, GateCheckerApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;

/// What `advance` did: where the task was, where it is now, and what the
/// gate found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advancement {
    pub from: Phase,
    pub task: Task,
    pub gate: GateReport,
}

pub struct TaskAdvancer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    gate_checker: GateChecker,
    pull_requests: Arc<dyn PullRequestRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskAdvancer {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        gate_checker: GateChecker,
        pull_requests: Arc<dyn PullRequestRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            gate_checker,
            pull_requests,
            worktrees,
            clock,
        }
    }
}

pub trait TaskAdvancerApi: Send + Sync {
    /// Acts on the outcome reported for the task's phase. The gate is checked
    /// first when the outcome needs it: if it passes the task moves, if it
    /// fails the task stays and a round is counted, and past the cap the task
    /// needs a human.
    fn advance(&self, slug: &TaskSlug) -> Result<Advancement, TaskError>;
}

impl TaskAdvancerApi for TaskAdvancer {
    fn advance(&self, slug: &TaskSlug) -> Result<Advancement, TaskError> {
        let task = self.finder.find(slug)?;
        let from = task.phase;
        let gate = self.check_gate(&task)?;
        let advanced = task.advance(&gate, self.clock.now())?;
        let advanced = self.attach_pull_request(from, advanced)?;
        let advanced = self.remember_verified_commit(from, advanced)?;
        self.remove_worktree_if_merged(from, &advanced)?;
        self.tasks.save(&advanced)?;
        Ok(Advancement {
            from,
            task: advanced,
            gate,
        })
    }
}

impl TaskAdvancer {
    fn check_gate(&self, task: &Task) -> Result<GateReport, TaskError> {
        if task.requires_gate() {
            self.gate_checker.check(task)
        } else {
            Ok(GateReport::not_required())
        }
    }

    /// Publishing ends with an open pull request; the task remembers it.
    fn attach_pull_request(&self, from: Phase, task: Task) -> Result<Task, TaskError> {
        if from != Phase::Publishing || task.phase != Phase::ReadyToReview {
            return Ok(task);
        }
        Ok(match self.pull_requests.find(&task.slug)? {
            Some(pull_request) => task.with_pull_request_url(pull_request.url),
            None => task,
        })
    }

    /// Where verification passed, so that a later round after requested
    /// changes can audit only what came after.
    fn remember_verified_commit(&self, from: Phase, task: Task) -> Result<Task, TaskError> {
        if from != Phase::Verification || task.phase != Phase::Publishing {
            return Ok(task);
        }
        let config = self.configs.find()?.ok_or(TaskError::NotInitialised)?;
        let worktree = Worktree::for_task(&task.slug, &config.base_branch);
        let state = self.worktrees.find(&worktree)?;
        Ok(task.with_verified_commit(state.map(|state| state.head)))
    }

    /// Once merged, the worktree and branch have nothing left to do.
    fn remove_worktree_if_merged(&self, from: Phase, task: &Task) -> Result<(), TaskError> {
        if from == Phase::ReadyToReview && task.phase == Phase::Merged {
            self.worktrees.delete(&task.slug)?;
        }
        Ok(())
    }
}
