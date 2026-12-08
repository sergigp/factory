use std::collections::HashSet;
use std::fs::{self, File, TryLockError};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use anyhow::Context;

use super::factory_paths::FactoryPaths;
use crate::domain::task::task_slug::TaskSlug;

const CREATION_LOCK: &str = "_creation";

/// How long a run lock that refuses is asked again before it is taken to
/// be held by a run of another process.
const PATIENCE: Duration = Duration::from_millis(100);

/// The tasks' locks: one held to change a task's record, one held for as
/// long as an agent runs the task.
pub trait TaskLockRepository: Send + Sync {
    fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<TaskLockGuard>;
    /// Takes the task's run lock, or `None` if an agent is running the task
    /// already.
    fn try_acquire_run(&self, slug: &TaskSlug) -> anyhow::Result<Option<TaskLockGuard>>;
    /// Whether an agent is running the task right now.
    fn is_running(&self, slug: &TaskSlug) -> anyhow::Result<bool>;
    /// Forgets the locks of a task whose record was removed. The caller may
    /// still hold one: the lock lives until it is dropped.
    fn forget(&self, slug: &TaskSlug) -> anyhow::Result<()>;
    /// Serialises task creation, where the slug may not exist yet.
    fn acquire_creation(&self) -> anyhow::Result<TaskLockGuard>;
}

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
    /// The run lock this is, among the ones this process holds.
    run: Option<PathBuf>,
}

impl Drop for TaskLockGuard {
    fn drop(&mut self) {
        if let Some(run) = &self.run {
            runs_here().remove(run);
        }
    }
}

impl TaskLocks {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl TaskLockRepository for TaskLocks {
    fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<TaskLockGuard> {
        self.lock(slug.as_str())
    }

    /// Takes the task's run lock, or `None` if an agent is running the task
    /// already. The system frees it when the process holding it ends, however
    /// it ends, so it never has to be cleaned up.
    fn try_acquire_run(&self, slug: &TaskSlug) -> anyhow::Result<Option<TaskLockGuard>> {
        let path = self.lock_file(&run_lock(slug));
        let mut runs = runs_here();
        if runs.contains(&path) {
            return Ok(None);
        }
        let file = self.open(&run_lock(slug))?;
        let taken = lasting(|| file.try_lock())
            .with_context(|| format!("could not lock the run of '{slug}'"))?;
        Ok(taken.then(|| {
            runs.insert(path.clone());
            TaskLockGuard {
                _file: file,
                run: Some(path),
            }
        }))
    }

    /// Whether an agent is running the task right now. A run of this
    /// process is known without touching its lock. For a run of another
    /// process the lock is asked for shared, for a moment: a run holds it
    /// exclusively, so two that ask at once never take each other for a
    /// run, and in this process asking and starting a run take turns, so
    /// neither is what refuses the other.
    fn is_running(&self, slug: &TaskSlug) -> anyhow::Result<bool> {
        let path = self.lock_file(&run_lock(slug));
        if !path.exists() {
            return Ok(false);
        }
        let runs = runs_here();
        if runs.contains(&path) {
            return Ok(true);
        }
        let file = self.open(&run_lock(slug))?;
        let free = lasting(|| file.try_lock_shared())
            .with_context(|| format!("could not ask about the run of '{slug}'"))?;
        Ok(!free)
    }

    /// Forgets the locks of a task whose record was removed. The caller may
    /// still hold one: the file goes, the lock lives until it is dropped.
    fn forget(&self, slug: &TaskSlug) -> anyhow::Result<()> {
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
    fn acquire_creation(&self) -> anyhow::Result<TaskLockGuard> {
        self.lock(CREATION_LOCK)
    }
}

impl TaskLocks {
    fn lock_file(&self, name: &str) -> std::path::PathBuf {
        self.paths.tasks_dir().join(format!("{name}.lock"))
    }

    fn lock(&self, name: &str) -> anyhow::Result<TaskLockGuard> {
        let file = self.open(name)?;
        file.lock()
            .with_context(|| format!("could not lock {}", self.lock_file(name).display()))?;
        Ok(TaskLockGuard {
            _file: file,
            run: None,
        })
    }

    fn open(&self, name: &str) -> anyhow::Result<File> {
        let dir = self.paths.tasks_dir();
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let path = self.lock_file(name);
        File::create(&path).with_context(|| format!("could not open lock {}", path.display()))
    }
}

/// The run locks this process holds, by their file. Whoever takes one or
/// asks about one holds this meanwhile, so they take turns.
fn runs_here() -> MutexGuard<'static, HashSet<PathBuf>> {
    static RUNS: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    RUNS.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|held| held.into_inner())
}

/// Whether a lock could be taken, asked again for a moment while it
/// cannot: a process being started holds a copy of every lock its parent
/// had open, until it becomes its own program, so a lock nobody holds any
/// more, or only asked about, can refuse for an instant. One that still
/// refuses after that is held.
#[allow(
    clippy::disallowed_methods,
    reason = "polls a process or a lock, not a test's wait"
)]
fn lasting(attempt: impl Fn() -> Result<(), TryLockError>) -> std::io::Result<bool> {
    let asked = Instant::now();
    loop {
        match attempt() {
            Ok(()) => return Ok(true),
            Err(TryLockError::Error(error)) => return Err(error),
            Err(TryLockError::WouldBlock) if asked.elapsed() >= PATIENCE => return Ok(false),
            Err(TryLockError::WouldBlock) => std::thread::sleep(PATIENCE / 50),
        }
    }
}

fn run_lock(slug: &TaskSlug) -> String {
    format!("{slug}.run")
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_say_an_agent_runs_the_task_only_while_a_run_holds_it() {
        let dir = TestFactoryDir::new();
        let locks = TaskLocks::new(dir.paths());
        let slug = TaskSlug::new("add-due-dates").unwrap();

        let never_run = locks.is_running(&slug).unwrap();
        let run = locks.try_acquire_run(&slug).unwrap();
        let running = locks.is_running(&slug).unwrap();
        let second_run = locks.try_acquire_run(&slug).unwrap().is_some();
        drop(run);
        let ended = locks.is_running(&slug).unwrap();

        assert_eq!(
            (never_run, running, second_run, ended),
            (false, true, false, false)
        );
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "baseline: waits with a sleep of its own; move it to `eventually`, then drop this"
    )]
    fn it_should_never_take_someone_asking_for_a_run() {
        let dir = TestFactoryDir::new();
        let locks = TaskLocks::new(dir.paths());
        let slug = TaskSlug::new("add-due-dates").unwrap();
        drop(locks.try_acquire_run(&slug).unwrap());
        let asking = Arc::new(AtomicBool::new(true));

        let askers: Vec<_> = (0..4)
            .map(|_| {
                let (locks, slug, asking) = (locks.clone(), slug.clone(), asking.clone());
                thread::spawn(move || {
                    while asking.load(Ordering::SeqCst) {
                        locks.is_running(&slug).unwrap();
                        thread::yield_now();
                    }
                })
            })
            .collect();
        let refused = (0..200)
            .filter(|_| locks.try_acquire_run(&slug).unwrap().is_none())
            .count();
        asking.store(false, Ordering::SeqCst);
        askers.into_iter().for_each(|asker| {
            asker.join().unwrap();
        });

        assert_eq!(refused, 0);
    }

    #[test]
    fn it_should_let_everyone_ask_at_once_about_a_task_nobody_runs() {
        let dir = TestFactoryDir::new();
        let locks = TaskLocks::new(dir.paths());
        let slug = TaskSlug::new("add-due-dates").unwrap();
        drop(locks.try_acquire_run(&slug).unwrap());

        let askers: Vec<_> = (0..4)
            .map(|_| {
                let (locks, slug) = (locks.clone(), slug.clone());
                thread::spawn(move || (0..2000).any(|_| locks.is_running(&slug).unwrap()))
            })
            .collect();
        let seen_running: Vec<bool> = askers
            .into_iter()
            .map(|asker| asker.join().unwrap())
            .collect();

        assert_eq!(seen_running, vec![false, false, false, false]);
    }
}
