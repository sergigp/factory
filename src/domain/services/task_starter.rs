use std::sync::Arc;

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

pub struct TaskStarter {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    worktrees: Arc<dyn WorktreeRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskStarter {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        worktrees: Arc<dyn WorktreeRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            configs,
            worktrees,
            clock,
        }
    }
}

pub trait TaskStarterApi: Send + Sync {
    /// Moves a task from Backlog to Planning and creates its worktree and
    /// branch from the repository's base branch.
    fn start(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
}

impl TaskStarterApi for TaskStarter {
    fn start(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let config = self.find_config()?;
        let started = self.finder.find(slug)?.start(self.clock.now())?;
        let worktree = Worktree::for_task(slug, &config.base_branch);
        self.worktrees.create(&worktree)?;
        let path = self.worktrees.find(&worktree)?.map(|state| state.path);
        let started = started.with_worktree_path(path);
        self.tasks.save(&started)?;
        Ok(started)
    }
}

impl TaskStarter {
    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }
}
