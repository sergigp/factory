use std::fs::{self, File, TryLockError};

use anyhow::Context;

use super::factory_paths::FactoryPaths;
use crate::domain::task::task_slug::TaskSlug;

const CREATION_LOCK: &str = "_creation";

/// One lock per task, so the binary and a UI can write at the same time
/// without one overwriting the other's read-modify-write. A second lock per
/// task says an agent is running it: it is held for as long as the agent
/// works, while the first is only held to change the task's record, so the
/// agent's own commands are not kept waiting.
#[derive(Clone)]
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

    /// Takes the task's run lock, or `None` if an agent is running the task
    /// already. The system frees it when the process holding it ends, however
    /// it ends, so it never has to be cleaned up.
    pub fn try_acquire_run(&self, slug: &TaskSlug) -> anyhow::Result<Option<TaskLockGuard>> {
        let file = self.open(&run_lock(slug))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(TaskLockGuard { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => {
                Err(error).with_context(|| format!("could not lock the run of '{slug}'"))
            }
        }
    }

    /// Whether an agent is running the task right now.
    pub fn is_running(&self, slug: &TaskSlug) -> anyhow::Result<bool> {
        if !self.lock_file(&run_lock(slug)).exists() {
            return Ok(false);
        }
        Ok(self.try_acquire_run(slug)?.is_none())
    }

    /// Forgets the locks of a task whose record was removed. The caller may
    /// still hold one: the file goes, the lock lives until it is dropped.
    pub fn forget(&self, slug: &TaskSlug) -> anyhow::Result<()> {
        [slug.to_string(), run_lock(slug)]
            .iter()
            .map(|name| self.lock_file(name))
            .filter(|path| path.exists())
            .try_for_each(|path| {
                fs::remove_file(&path)
                    .with_context(|| format!("could not remove {}", path.display()))
            })
    }

    /// Serialises task creation, where the slug may not exist yet.
    pub fn acquire_creation(&self) -> anyhow::Result<TaskLockGuard> {
        self.lock(CREATION_LOCK)
    }

    fn lock_file(&self, name: &str) -> std::path::PathBuf {
        self.paths.tasks_dir().join(format!("{name}.lock"))
    }

    fn lock(&self, name: &str) -> anyhow::Result<TaskLockGuard> {
        let file = self.open(name)?;
        file.lock()
            .with_context(|| format!("could not lock {}", self.lock_file(name).display()))?;
        Ok(TaskLockGuard { _file: file })
    }

    fn open(&self, name: &str) -> anyhow::Result<File> {
        let dir = self.paths.tasks_dir();
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = self.lock_file(name);
        File::create(&path).with_context(|| format!("could not open lock {}", path.display()))
    }
}

fn run_lock(slug: &TaskSlug) -> String {
    format!("{slug}.run")
}
