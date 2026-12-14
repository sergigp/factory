use super::next_step::NextStep;
use super::task_summary::TaskSummary;
use crate::domain::attachment::attachment::Attachment;
use crate::domain::gate::green_gate::GreenGate;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::playbook::playbook::Playbook;
use crate::domain::worktree::branch_changes::BranchChanges;

/// A task as `factory status` shows it: its summary plus what only the
/// status of one task computes.
#[derive(Debug)]
pub struct TaskStatus {
    pub summary: TaskSummary,
    /// The phase's playbook, `None` where no agent works, or why the phase
    /// has no usable one: the problem is part of the status, not a reason
    /// to hide the task.
    pub playbook: Result<Option<Playbook>, PlaybookError>,
    /// The task's images, in the order attached.
    pub attachments: Vec<Attachment>,
    /// What the task's branch changed; only while it has a worktree.
    pub changes: Option<BranchChanges>,
    /// Where the plan is, in the task's worktree, if the project says where
    /// its plans go.
    pub plan: Option<String>,
    /// The revise rounds allowed before the task waits for a person; only
    /// in review and revise.
    pub review_round_cap: Option<u32>,
    /// How many comments of the pull request wait for an outcome.
    pub comments_waiting: usize,
    /// The step that resumes the task, when only a human's decision on its
    /// findings can.
    pub decision_step: Option<NextStep>,
    /// The last gate that passed with its commands, if any.
    pub green_gate: Option<GreenGate>,
    /// Whether a gate or `factory heavy` of the task waits for a slot.
    pub queued_for_slot: bool,
}
