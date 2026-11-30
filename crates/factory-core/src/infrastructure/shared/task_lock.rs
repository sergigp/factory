use std::fs::{self, File};

use anyhow::Context;

use super::factory_paths::FactoryPaths;
use crate::domain::task::task_slug::TaskSlug;

const CREATION_LOCK: &str = "_creation";

/// One lock per task, so the binary and a UI can write at the same time
/// without one overwriting the other's read-modify-write.
pub struct TaskLocks {
    paths: FactoryPaths,
}

/// Held for the duration of a command; released when dropped.
pub struct TaskLockGuard {
    _file: File,
}

impl TaskLocks {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }

    pub fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<TaskLockGuard> {
        self.lock(slug.as_str())
    }

    /// Forgets the lock of a task whose record was removed. The caller may
    /// still hold it: the file goes, the lock lives until it is dropped.
    pub fn forget(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        let path = self.lock_file(slug.as_str());
        if !path.exists() {
            return Ok(());
        }
        fs::remove_file(&path).with_context(|| format!("could not remove {}", path.display()))
    }

    /// Serialises task creation, where the slug may not exist yet.
    pub fn acquire_creation(&self) -> anyhow::Result<TaskLockGuard> {
        self.lock(CREATION_LOCK)
    }

    fn lock_file(&self, name: &str) -> std::path::PathBuf {
        self.paths.tasks_dir().join(format!("{name}.lock"))
    }

    fn lock(&self, name: &str) -> anyhow::Result<TaskLockGuard> {
        let dir = self.paths.tasks_dir();
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = self.lock_file(name);
        let file = File::create(&path)
            .with_context(|| format!("could not open lock {}", path.display()))?;
        file.lock()
            .with_context(|| format!("could not lock {}", path.display()))?;
        Ok(TaskLockGuard { _file: file })
    }
}
