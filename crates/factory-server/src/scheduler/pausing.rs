use chrono::{DateTime, Utc};
use factory_core::api::error::ApiError;

use super::pauses::Pauses;
use super::state::State;
use super::task_key::nowhere;
use super::{STARTING_GRACE, Scheduler};

impl Scheduler {
    pub(super) fn ensure_project(&self, name: &str) -> Result<(), ApiError> {
        self.inner.api.open(&nowhere().named(name)).map(|_| ())
    }

    /// Saves the pauses before they take effect, so the scheduler is never
    /// paused for something a restart would forget.
    pub(super) fn change_pauses(
        &self,
        change: impl FnOnce(Pauses) -> Pauses,
    ) -> Result<(), ApiError> {
        let mut state = self.state();
        let pauses = change(state.pauses.clone());
        self.inner.pauses.save(&pauses)?;
        state.pauses = pauses;
        Ok(())
    }

    /// Starts no agent from the queue until the usage limit resets. Saved like the
    /// pauses; a wait that cannot be saved still holds, said on the error stream.
    pub(super) fn wait_for_usage_limit(&self, resets_at: Option<DateTime<Utc>>) {
        let mut state = self.state();
        let pauses = (state.pauses.clone()).waiting_for_usage_limit(resets_at, self.now());
        if let Err(error) = self.inner.pauses.save(&pauses) {
            eprintln!("factory server: could not save the usage limit wait: {error:#}");
        }
        state.pauses = pauses;
    }

    pub(super) fn now(&self) -> DateTime<Utc> {
        self.inner.clock.now()
    }

    /// Waits for every run that was allowed to start an agent to say it
    /// did, or to end.
    pub(super) fn wait_for_starts(&self) {
        let starting = |state: &mut State| state.runs.iter().any(|run| run.starting);
        let _ = self
            .inner
            .moved
            .wait_timeout_while(self.state(), STARTING_GRACE, starting);
    }
}
