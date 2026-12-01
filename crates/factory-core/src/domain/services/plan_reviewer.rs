use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct PlanReviewer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl PlanReviewer {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            clock,
        }
    }
}

pub trait PlanReviewerApi: Send + Sync {
    /// A human approves the plan and starts the build: Ready to build to
    /// Building.
    fn build(&self, slug: &TaskSlug) -> Result<Task, TaskError>;
    /// A human sends the plan back: Ready to build to Planning.
    fn give_feedback(&self, slug: &TaskSlug, feedback: String) -> Result<Task, TaskError>;
}

impl PlanReviewerApi for PlanReviewer {
    fn build(&self, slug: &TaskSlug) -> Result<Task, TaskError> {
        let approved = self.finder.find(slug)?.build(self.clock.now())?;
        self.tasks.save(&approved)?;
        Ok(approved)
    }

    fn give_feedback(&self, slug: &TaskSlug, feedback: String) -> Result<Task, TaskError> {
        let returned = self
            .finder
            .find(slug)?
            .give_feedback(feedback, self.clock.now())?;
        self.tasks.save(&returned)?;
        Ok(returned)
    }
}
