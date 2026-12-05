use super::phase::Phase;

/// The plan gap that blocks a task: the phase it sent the task back
/// from, and the agent's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanGap {
    pub from: Phase,
    pub reason: Option<String>,
}
