use std::path::Path;

use super::phase_run::PhaseRun;
use crate::domain::task::phase::Phase;

/// Told what happens while a task is driven, as it happens: an agent's
/// session can take a long time, and whoever started it wants to follow it.
pub trait RunObserver {
    fn agent_started(&self, phase: Phase, log: &Path);
    fn phase_ended(&self, run: &PhaseRun);
}

/// For whoever only wants the result.
pub struct SilentObserver;

impl RunObserver for SilentObserver {
    fn agent_started(&self, _phase: Phase, _log: &Path) {}
    fn phase_ended(&self, _run: &PhaseRun) {}
}
