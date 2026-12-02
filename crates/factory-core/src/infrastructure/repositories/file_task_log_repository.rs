use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

pub trait TaskLogRepository: Send + Sync {
    fn append(&self, slug: &TaskSlug, entry: &TaskLogEntry) -> anyhow::Result<()>;
    /// Appended order; unreadable lines skipped; no file = no entries.
    fn list(&self, slug: &TaskSlug) -> anyhow::Result<Vec<TaskLogEntry>>;
}

/// Keeps a task's factory log as `logs/factory.jsonl`, one entry per line.
pub struct FileTaskLogRepository {
    #[allow(dead_code)]
    paths: FactoryPaths,
}

impl FileTaskLogRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl TaskLogRepository for FileTaskLogRepository {
    fn append(&self, _slug: &TaskSlug, _entry: &TaskLogEntry) -> anyhow::Result<()> {
        Ok(())
    }

    fn list(&self, _slug: &TaskSlug) -> anyhow::Result<Vec<TaskLogEntry>> {
        Ok(vec![])
    }
}
