use std::sync::Arc;

use super::timeline_finder::{TimelineFinder, TimelineFinderApi};
use crate::domain::task::errors::TaskError;
use crate::domain::task_log::activity::Activity;
use crate::domain::task_log::activity_page::ActivityPage;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;

pub struct ActivityFinder {
    tasks: Arc<dyn TaskRepository>,
    timeline: TimelineFinder,
}

impl ActivityFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, timeline: TimelineFinder) -> Self {
        Self { tasks, timeline }
    }
}

pub trait ActivityFinderApi: Send + Sync {
    /// Every task's timeline without usage, merged into the page asked for.
    fn find(&self, page: &ActivityPage) -> Result<Activity, TaskError>;
}

impl ActivityFinderApi for ActivityFinder {
    fn find(&self, page: &ActivityPage) -> Result<Activity, TaskError> {
        let timelines = self
            .tasks
            .list()?
            .into_iter()
            .map(|task| {
                let timeline = self.timeline.find_without_usage(&task)?;
                Ok((task, timeline))
            })
            .collect::<Result<Vec<_>, TaskError>>()?;
        Ok(Activity::of(timelines, page))
    }
}
