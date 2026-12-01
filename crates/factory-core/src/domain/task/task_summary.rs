use super::task::Task;

/// A task with what a board shows next to it, read from the task's files
/// and locks only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSummary {
    pub task: Task,
    /// Whether an agent is working on the task right now.
    pub agent_running: bool,
    /// How many questions wait for a human.
    pub open_questions: usize,
    /// How many findings wait for a human's decision.
    pub findings_awaiting_decision: usize,
}
