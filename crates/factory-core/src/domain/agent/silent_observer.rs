use super::phase_run::PhaseRun;
use super::run_observer::RunObserver;
use crate::domain::task::phase::Phase;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::session_log_location::SessionLogLocation;

/// For whoever only wants the result.
pub struct SilentObserver;

impl RunObserver for SilentObserver {
    fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, _log: &SessionLogLocation) {}
    fn phase_ended(&self, _run: &PhaseRun) {}
}
