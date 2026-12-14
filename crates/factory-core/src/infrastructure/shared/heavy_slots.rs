use std::fs::File;
use std::path::PathBuf;

use super::factory_paths::FactoryPaths;
use crate::domain::task::task_slug::TaskSlug;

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
    fn acquire(&self, _slug: &TaskSlug) -> anyhow::Result<HeavySlotGuard> {
        Ok(HeavySlotGuard {
            _file: File::open("/dev/null")?,
        })
    }

    fn try_acquire(&self) -> anyhow::Result<Option<HeavySlotGuard>> {
        Ok(None)
    }

    fn is_queued(&self, _slug: &TaskSlug) -> anyhow::Result<bool> {
        Ok(false)
    }
}
