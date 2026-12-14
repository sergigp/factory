use std::sync::Arc;

use super::task_numberer::{TaskNumberer, TaskNumbererApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

pub struct TaskCreator {
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    numberer: TaskNumberer,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskCreator {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        numberer: TaskNumberer,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tasks,
            configs,
            numberer,
            locks,
            clock,
        }
    }
}

pub trait TaskCreatorApi: Send + Sync {
    /// Adds a task: holding the creation lock, numbers the tasks stored
    /// without one, then creates it as `create` does.
    fn add(
        &self,
        slug: TaskSlug,
        description: TaskDescription,
        auto_build: bool,
    ) -> Result<Task, TaskError>;
    /// Captures a task in Backlog, numbered after the project's highest
    /// number; the caller holds the creation lock. Fails if the slug is taken, or if the
    /// factory is not set up in the repository yet.
    fn create(
        &self,
        slug: TaskSlug,
        description: TaskDescription,
        auto_build: bool,
    ) -> Result<Task, TaskError>;
}

impl TaskCreatorApi for TaskCreator {
    fn add(
        &self,
        slug: TaskSlug,
        description: TaskDescription,
        auto_build: bool,
    ) -> Result<Task, TaskError> {
        let _lock = self.locks.acquire_creation()?;
        self.numberer.number_unnumbered()?;
        self.create(slug, description, auto_build)
    }

    fn create(
        &self,
        slug: TaskSlug,
        description: TaskDescription,
        auto_build: bool,
    ) -> Result<Task, TaskError> {
        self.ensure_initialised()?;
        self.ensure_absent(&slug)?;
        let last = self
            .tasks
            .list()?
            .iter()
            .filter_map(|task| task.number)
            .max();
        let task = Task::create(slug, description, self.clock.now())
            .with_number(TaskNumber::after(last))
            .with_auto_build(auto_build);
        self.tasks.save(&task)?;
        Ok(task)
    }
}

impl TaskCreator {
    fn ensure_initialised(&self) -> Result<(), TaskError> {
        self.configs
            .find()?
            .map(|_| ())
            .ok_or(TaskError::NotInitialised)
    }

    fn ensure_absent(&self, slug: &TaskSlug) -> Result<(), TaskError> {
        match self.tasks.find(slug)? {
            Some(_) => Err(TaskError::AlreadyExists(slug.clone())),
            None => Ok(()),
        }
    }
}
