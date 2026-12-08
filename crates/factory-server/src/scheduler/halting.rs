use std::path::PathBuf;
use std::time::Duration;

use super::state::State;
use super::{STARTING_GRACE, Scheduler, TaskKey};

/// How long a cancel waits, at most, for the session it stopped to end.
const HALT_GRACE: Duration = Duration::from_secs(10);

impl Scheduler {
    pub(super) fn mark_halted(&self, key: &TaskKey) {
        let mut state = self.state();
        state.halted.insert(key.clone());
        if let Some(run) = state.run_mut(key) {
            run.halted = true;
        }
    }

    /// The task's cancel answered: runs may start for it again.
    pub(super) fn let_go(&self, key: &TaskKey) {
        self.state().halted.remove(key);
        self.wake();
    }

    /// Stops the session at work on the task, once a run that was allowed
    /// to start one said it did. Says the log of the one it stopped, if
    /// there was one.
    pub(super) fn stop_session_of(&self, key: &TaskKey) -> Option<PathBuf> {
        let starting = |state: &mut State| state.run(key).is_some_and(|run| run.starting);
        let (state, _) = self
            .inner
            .moved
            .wait_timeout_while(self.state(), STARTING_GRACE, starting)
            .unwrap_or_else(|held| held.into_inner());
        let log = state
            .run(key)
            .and_then(|run| run.log.as_ref().map(|log| log.path.clone()));
        drop(state);
        log.inspect(|log| self.inner.agents.stop_session(log))
    }

    /// Waits until no session is at work on the task, at most `HALT_GRACE`.
    pub(super) fn wait_for_session_end(&self, key: &TaskKey) {
        let at_work = |state: &mut State| state.run(key).is_some_and(|run| run.log.is_some());
        let _ = self
            .inner
            .moved
            .wait_timeout_while(self.state(), HALT_GRACE, at_work);
    }
}
