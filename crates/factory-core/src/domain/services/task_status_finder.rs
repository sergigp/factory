use std::path::Path;
use std::sync::Arc;

use super::branch_changes_finder::{BranchChangesFinder, BranchChangesFinderApi};
use super::playbook_finder::{PlaybookFinder, PlaybookFinderApi};
use super::task_lister::{TaskLister, TaskListerApi};
use crate::domain::attachment::attachment::Attachment;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::domain::task::next_step::NextStep;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_status::TaskStatus;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_green_gate_repository::GreenGateRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;
use crate::infrastructure::shared::heavy_slots::HeavySlotRepository;

pub struct TaskStatusFinder {
    lister: TaskLister,
    playbooks: PlaybookFinder,
    changes: BranchChangesFinder,
    configs: Arc<dyn ConfigRepository>,
    findings: Arc<dyn FindingRepository>,
    attachments: Arc<dyn AttachmentRepository>,
    comments: Arc<dyn CommentRepository>,
    green_gates: Arc<dyn GreenGateRepository>,
    slots: Arc<dyn HeavySlotRepository>,
}

impl TaskStatusFinder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        lister: TaskLister,
        playbooks: PlaybookFinder,
        changes: BranchChangesFinder,
        configs: Arc<dyn ConfigRepository>,
        findings: Arc<dyn FindingRepository>,
        attachments: Arc<dyn AttachmentRepository>,
        comments: Arc<dyn CommentRepository>,
        green_gates: Arc<dyn GreenGateRepository>,
        slots: Arc<dyn HeavySlotRepository>,
    ) -> Self {
        Self {
            lister,
            playbooks,
            changes,
            configs,
            findings,
            attachments,
            comments,
            green_gates,
            slots,
        }
    }
}

pub trait TaskStatusFinderApi: Send + Sync {
    /// The task's summary plus what its status shows: the phase's playbook
    /// (or why it is unusable), its attachments, its branch's changes, its
    /// plan in the worktree, the review round cap in review and revise,
    /// how many comments wait, and the decision step of a task blocked on
    /// findings. Fails with `NotFound` if the task does not exist, and
    /// with `NotInitialised` in review or revise without a config.
    fn find(&self, slug: &TaskSlug) -> Result<TaskStatus, TaskError>;
}

impl TaskStatusFinderApi for TaskStatusFinder {
    fn find(&self, slug: &TaskSlug) -> Result<TaskStatus, TaskError> {
        let summary = self.lister.find(slug)?;
        let task = &summary.task;
        let playbook = self.playbooks.find(task.phase);
        let decision_step = self.decision_step(task)?;
        let attachments = self.list_attachments(slug)?;
        let review_round_cap = self.review_round_cap(task)?;
        let comments_waiting = self.count_comments_waiting(slug)?;
        let changes = self.changes.find(task)?;
        let plan = self.plan_in_worktree(task);
        Ok(TaskStatus {
            summary,
            playbook,
            attachments,
            changes,
            plan,
            review_round_cap,
            comments_waiting,
            decision_step,
            green_gate: self.green_gates.find(slug)?,
            queued_for_slot: self.slots.is_queued(slug)?,
        })
    }
}

impl TaskStatusFinder {
    /// Findings are read only for a task that may wait on their decision.
    fn decision_step(&self, task: &Task) -> Result<Option<NextStep>, TaskError> {
        if !task.awaits_finding_decisions() {
            return Ok(None);
        }
        Ok(task.decision_step(&self.findings.list(&task.slug)?))
    }

    fn list_attachments(&self, slug: &TaskSlug) -> Result<Vec<Attachment>, TaskError> {
        Ok(self.attachments.list(slug)?)
    }

    /// Only review and revise count rounds, so only they need the config.
    fn review_round_cap(&self, task: &Task) -> Result<Option<u32>, TaskError> {
        if !task.phase.counts_review_rounds() {
            return Ok(None);
        }
        Ok(Some(self.find_config()?.review.max_rounds))
    }

    fn count_comments_waiting(&self, slug: &TaskSlug) -> Result<usize, TaskError> {
        Ok(self
            .comments
            .list(slug)?
            .iter()
            .filter(|comment| comment.waits())
            .count())
    }

    /// Where the task's plan is, while the task has a worktree and if the
    /// project said where its plans go. A config that cannot be read
    /// leaves the plan out rather than failing the status.
    fn plan_in_worktree(&self, task: &Task) -> Option<String> {
        let worktree = task.worktree_path.as_ref()?;
        let plan = self.find_config().ok()?.plan_path(&task.slug)?;
        Some(Path::new(worktree).join(plan).display().to_string())
    }

    fn find_config(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }
}
