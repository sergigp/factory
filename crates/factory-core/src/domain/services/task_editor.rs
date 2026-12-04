use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct TaskEditor {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskEditor {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            clock,
        }
    }
}

pub trait TaskEditorApi: Send + Sync {
    /// Gives a backlog task a new description, which clears its title. The
    /// caller holds the task's lock. Saves only when the task changed.
    fn edit(&self, slug: &TaskSlug, description: TaskDescription) -> Result<Task, TaskError>;
}

impl TaskEditorApi for TaskEditor {
    fn edit(&self, slug: &TaskSlug, description: TaskDescription) -> Result<Task, TaskError> {
        let task = self.finder.find(slug)?;
        let edited = task.clone().edit(description, self.clock.now())?;
        if edited != task {
            self.tasks.save(&edited)?;
        }
        Ok(edited)
    }
}
