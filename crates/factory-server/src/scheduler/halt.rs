use factory_core::api::error::ApiError;

use super::{Scheduler, TaskKey};

const REFUSED_CANCEL: &str = "the agent was stopped for a cancel that was refused";

/// A task held out of the scheduler while it is cancelled; let go when
/// dropped.
pub struct Halt {
    scheduler: Scheduler,
    key: TaskKey,
    /// Whether a session at work was stopped.
    stopped: bool,
}

impl Halt {
    pub(super) fn new(scheduler: Scheduler, key: TaskKey, stopped: bool) -> Self {
        Self {
            scheduler,
            key,
            stopped,
        }
    }

    /// The cancel was refused: a task whose agent was stopped gets the
    /// problem "<REFUSED_CANCEL>: <error message>", so it is not started
    /// again behind the human's back; one whose agent was not, nothing.
    pub fn refused(self, error: &ApiError) {}
}

impl Drop for Halt {
    /// Removes the task from the halted ones and wakes the scheduler.
    fn drop(&mut self) {}
}
