use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Context;

use super::factory_paths::FactoryPaths;
use crate::domain::task::task_slug::TaskSlug;

/// How often a waiter asks again.
const POLL: Duration = Duration::from_millis(100);

/// The machine's pool of heavy-work slots, shared by every project.
pub trait HeavySlotRepository: Send + Sync {
    /// Takes a free slot, waiting while every slot is held; the task shows
    /// as queued until it has one. Freed when the guard drops or the
    /// process ends.
    fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<HeavySlotGuard>;
    /// Takes a free slot if there is one, without waiting.
    fn try_acquire(&self) -> anyhow::Result<Option<HeavySlotGuard>>;
    /// Whether a gate or `factory heavy` of the task waits for a slot now.
    fn is_queued(&self, slug: &TaskSlug) -> anyhow::Result<bool>;
}

/// `<factory home>/heavy/slot-<n>.lock` for n in 0..slots, and
/// `<task_dir>/queued.lock` held while the task waits.
pub struct HeavySlots {
    paths: FactoryPaths,
    factory_home: PathBuf,
    slots: usize,
}

pub struct HeavySlotGuard {
    _file: File,
}

impl HeavySlots {
    pub fn new(paths: FactoryPaths, factory_home: PathBuf, slots: usize) -> Self {
        Self {
            paths,
            factory_home,
            slots,
        }
    }
}

impl HeavySlotRepository for HeavySlots {
    fn acquire(&self, slug: &TaskSlug) -> anyhow::Result<HeavySlotGuard> {
        if let Some(slot) = self.try_acquire()? {
            return Ok(slot);
        }
        let queued = open(&self.queued_file(slug))?;
        queued
            .lock()
            .with_context(|| format!("could not queue '{slug}'"))?;
        self.wait()
    }

    fn try_acquire(&self) -> anyhow::Result<Option<HeavySlotGuard>> {
        for slot in 0..self.slots {
            let path = self
                .factory_home
                .join("heavy")
                .join(format!("slot-{slot}.lock"));
            let file = open(&path)?;
            match file.try_lock() {
                Ok(()) => return Ok(Some(HeavySlotGuard { _file: file })),
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(error)) => {
                    return Err(error)
                        .with_context(|| format!("could not lock {}", path.display()));
                }
            }
        }
        Ok(None)
    }

    /// Asked with a shared lock, which a waiter's exclusive one refuses, so
    /// two asking at once never take each other for a waiter.
    fn is_queued(&self, slug: &TaskSlug) -> anyhow::Result<bool> {
        let path = self.queued_file(slug);
        if !path.exists() {
            return Ok(false);
        }
        let file =
            File::open(&path).with_context(|| format!("could not open {}", path.display()))?;
        match file.try_lock_shared() {
            Ok(()) => Ok(false),
            Err(TryLockError::WouldBlock) => Ok(true),
            Err(TryLockError::Error(error)) => {
                Err(error).with_context(|| format!("could not ask about {}", path.display()))
            }
        }
    }
}

impl HeavySlots {
    fn queued_file(&self, slug: &TaskSlug) -> PathBuf {
        self.paths.task_dir(slug).join("queued.lock")
    }

    /// Asks for a slot until one is free: a lock cannot be waited for on
    /// any of several files.
    #[allow(clippy::disallowed_methods, reason = "polls a lock, not a test's wait")]
    fn wait(&self) -> anyhow::Result<HeavySlotGuard> {
        loop {
            if let Some(slot) = self.try_acquire()? {
                return Ok(slot);
            }
            std::thread::sleep(POLL);
        }
    }
}

fn open(path: &Path) -> anyhow::Result<File> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
    }
    File::create(path).with_context(|| format!("could not open lock {}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{eventually, slug};

    /// How long a test waits for what must happen.
    const LONG: Duration = Duration::from_secs(30);

    #[test]
    fn it_should_give_a_free_slot_at_once() {
        let dir = TestFactoryDir::new();

        let guard = slots(&dir, 1).try_acquire().unwrap();

        assert!(guard.is_some());
    }

    #[test]
    fn it_should_wait_while_every_slot_is_held() {
        let dir = TestFactoryDir::new();
        let slots = Arc::new(slots(&dir, 1));
        let first = slots.acquire(&slug()).unwrap();

        let second = {
            let slots = slots.clone();
            thread::spawn(move || slots.acquire(&slug()).unwrap())
        };

        assert!(eventually(LONG, || slots.is_queued(&slug()).unwrap()));
        assert!(!second.is_finished());
        drop(first);
        let _second = second.join().unwrap();
        assert!(eventually(LONG, || !slots.is_queued(&slug()).unwrap()));
    }

    #[test]
    fn it_should_give_as_many_slots_as_configured() {
        let dir = TestFactoryDir::new();
        let slots = slots(&dir, 2);

        let held = [slots.try_acquire().unwrap(), slots.try_acquire().unwrap()];
        let third = slots.try_acquire().unwrap();

        assert_eq!(held.map(|guard| guard.is_some()), [true, true]);
        assert!(third.is_none());
    }

    #[test]
    fn it_should_free_a_slot_when_the_guard_drops() {
        let dir = TestFactoryDir::new();
        let slots = slots(&dir, 1);
        drop(slots.try_acquire().unwrap());

        let again = slots.try_acquire().unwrap();

        assert!(again.is_some());
    }

    fn slots(dir: &TestFactoryDir, count: usize) -> HeavySlots {
        HeavySlots::new(dir.paths(), dir.home(), count)
    }
}
