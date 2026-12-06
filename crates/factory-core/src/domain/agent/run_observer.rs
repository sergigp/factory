use std::path::Path;

use super::phase_run::PhaseRun;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;

/// Told what happens while a task is driven, as it happens: an agent's
/// session can take a long time, and whoever started it wants to follow it.
pub trait RunObserver {
    /// The run holds the task: from here on, whoever reads the task finds
    /// an agent running it, until the run ends, also when it ends before
    /// it is accepted.
    fn run_held(&self, _slug: &TaskSlug) {}

    /// The run holds the task and everything it needs is there: from here
    /// on it only waits for agents and gates.
    fn run_accepted(&self, _slug: &TaskSlug) {}

    fn agent_started(&self, slug: &TaskSlug, phase: Phase, log: &Path);

    fn phase_ended(&self, run: &PhaseRun);

    /// The run watched the task's pull request: the task is as `task`
    /// says now.
    fn watched(&self, _task: &Task) {}

    /// Whether the run goes on with the task's phase. It is asked before
    /// each phase, the first one too, while the next move is an agent's:
    /// right before an agent's start is recorded on the task, which
    /// `agent_started` follows at once, or before a report nobody acted on
    /// is (the task then has one, and no agent starts). Whoever drives
    /// many tasks says no to stop starting agents without stopping the one
    /// at work: the run then ends where the task is.
    fn goes_on(&self, _task: &Task) -> bool {
        true
    }
}

/// For whoever only wants the result.
pub struct SilentObserver;

impl RunObserver for SilentObserver {
    fn agent_started(&self, _slug: &TaskSlug, _phase: Phase, _log: &Path) {}
    fn phase_ended(&self, _run: &PhaseRun) {}
}
