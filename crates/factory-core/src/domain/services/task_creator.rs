use std::sync::Arc;

use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct TaskCreator {
    tasks: Arc<dyn TaskRepository>,
    configs: Arc<dyn ConfigRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskCreator {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tasks,
            configs,
            clock,
        }
    }
}

pub trait TaskCreatorApi: Send + Sync {
    /// Captures a task in Backlog, numbered after the project's highest
    /// number; the caller holds the creation lock. Fails if the slug is taken, or if the
    /// factory is not set up in the repository yet.
    fn create(&self, slug: TaskSlug, description: TaskDescription) -> Result<Task, TaskError>;
}

impl TaskCreatorApi for TaskCreator {
    fn create(&self, slug: TaskSlug, description: TaskDescription) -> Result<Task, TaskError> {
        self.ensure_initialised()?;
        self.ensure_absent(&slug)?;
        let last = self
            .tasks
            .list()?
            .iter()
            .filter_map(|task| task.number)
            .max();
        let task =
            Task::create(slug, description, self.clock.now()).with_number(TaskNumber::after(last));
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
