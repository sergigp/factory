use chrono::{DateTime, Utc};

use super::plan_progress::PlanProgress;
use super::task::Task;
use crate::domain::attachment::attachment_name::AttachmentName;

/// A task with what a board shows next to it, read from the task's files
/// and locks only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSummary {
    pub task: Task,
    /// Whether an agent is working on the task right now.
    pub agent_running: bool,
    /// When the agent at work started its session; only while
    /// `agent_running`.
    pub agent_started_at: Option<DateTime<Utc>>,
    /// How many questions wait for a human.
    pub open_questions: usize,
    /// How many findings wait for a human's decision.
    pub findings_awaiting_decision: usize,
    /// The checklist of the plan's `tasks.md`; only for a task in building.
    pub plan_progress: Option<PlanProgress>,
    /// Closed or cancelled before the last 7 days.
    pub archived: bool,
    /// The images a human attached, in the order attached.
    pub attachments: Vec<AttachmentName>,
}
