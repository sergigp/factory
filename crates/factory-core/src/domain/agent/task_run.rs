use super::phase_run::PhaseRun;
use crate::domain::task::task::Task;

/// What driving a task came to: every phase that was run, in order, and the
/// task where it stopped because the next move is not an agent's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRun {
    pub phases: Vec<PhaseRun>,
    pub task: Task,
}
