use std::path::{Path, PathBuf};

use super::{Scheduler, TaskKey};

/// A task held out of the scheduler while it is cancelled; let go when
/// dropped.
pub struct Halt {
    scheduler: Scheduler,
    key: TaskKey,
    /// The log of the session at work that was stopped, if there was one.
    stopped: Option<PathBuf>,
}

impl Halt {
    pub(super) fn new(scheduler: Scheduler, key: TaskKey, stopped: Option<PathBuf>) -> Self {
        Self {
            scheduler,
            key,
            stopped,
        }
    }

    /// The log of the session at work the halt stopped, if it stopped one.
    pub fn stopped(&self) -> Option<&Path> {
        self.stopped.as_deref()
    }
}

impl Drop for Halt {
    /// Removes the task from the halted ones and wakes the scheduler.
    fn drop(&mut self) {
        self.scheduler.let_go(&self.key);
    }
}
