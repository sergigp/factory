use std::sync::Arc;

use crate::domain::task::archive::Archive;
use crate::domain::task::archive_page::ArchivePage;
use crate::domain::task::archive_stats::ArchiveStats;
use crate::domain::task::errors::TaskError;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;

pub struct ArchiveFinder {
    tasks: Arc<dyn TaskRepository>,
    clock: Arc<dyn Clock>,
}

impl ArchiveFinder {
    pub fn new(tasks: Arc<dyn TaskRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { tasks, clock }
    }
}

pub trait ArchiveFinderApi: Send + Sync {
    /// The page of the archive asked for, as of the clock's today.
    fn find(&self, page: &ArchivePage) -> Result<Archive, TaskError>;
    /// The stats of the tasks ended in the last 30 days, as of the clock's today.
    fn stats(&self) -> Result<ArchiveStats, TaskError>;
}

impl ArchiveFinderApi for ArchiveFinder {
    fn find(&self, page: &ArchivePage) -> Result<Archive, TaskError> {
        Ok(Archive::of(
            self.tasks.list()?,
            self.clock.start_of_today(),
            page,
        ))
    }

    fn stats(&self) -> Result<ArchiveStats, TaskError> {
        Ok(ArchiveStats::of(
            &self.tasks.list()?,
            self.clock.start_of_today(),
        ))
    }
}
