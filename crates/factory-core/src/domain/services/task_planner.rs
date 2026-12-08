use std::sync::Arc;

use super::readiness_checker::{ReadinessChecker, ReadinessCheckerApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::worktree::worktree::Worktree;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::git_worktree_repository::WorktreeRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskPlanner {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    readiness: ReadinessChecker,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskPlanner {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        readiness: ReadinessChecker,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            worktrees,
            readiness,
            locks,
            clock,
        }
    }
}

pub trait TaskPlannerApi: Send + Sync {
    /// Moves a task from Backlog to Planning and creates its worktree and
    /// branch from the repository's base branch. A project that is not
    /// ready refuses, before anything is created.
    fn plan(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskPlannerApi for TaskPlanner {
    fn plan(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        let config = self.find_config()?;
        let planned = self.finder.find(slug)?.plan(self.clock.now())?;
        self.readiness.ensure_ready()?;
        let worktree = Worktree::for_task(slug, &config.base_branch);
        self.worktrees.create(&worktree)?;
        let path = self.worktrees.find(&worktree)?.map(|state| state.path);
        let planned = planned.with_worktree_path(path);
        self.tasks.save(&planned)?;
        Ok(planned)
    }
}

impl TaskPlanner {
    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }
}
