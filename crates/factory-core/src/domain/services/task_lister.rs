use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::plan_progress::PlanProgress;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_summary::TaskSummary;
use crate::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_plan_repository::PlanRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

/// The plan file whose checklist is a build's progress.
const TASK_LIST: &str = "tasks.md";

/// Reads tasks with what a board shows next to each: whether an agent runs
/// it, what waits for a human, how far a build has got and its images' names.
/// Only task files, locks, attachment folders and a building task's task list
/// are read, so it stays fast however
/// many tasks there are.
#[derive(Clone)]
pub struct TaskLister {
    finder: TaskFinder,
    questions: Arc<dyn QuestionRepository>,
    findings: Arc<dyn FindingRepository>,
    plans: Arc<dyn PlanRepository>,
    attachments: Arc<dyn AttachmentRepository>,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskLister {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        questions: Arc<dyn QuestionRepository>,
        findings: Arc<dyn FindingRepository>,
        plans: Arc<dyn PlanRepository>,
        attachments: Arc<dyn AttachmentRepository>,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks),
            questions,
            findings,
            plans,
            attachments,
            locks,
            clock,
        }
    }
}

pub trait TaskListerApi: Send + Sync {
    /// Every task that is not archived, oldest first.
    fn list(&self) -> Result<Vec<TaskSummary>, TaskError>;
    /// The tasks whose next move is a human's, oldest first.
    fn list_waiting_on_human(&self) -> Result<Vec<TaskSummary>, TaskError>;
    /// Fails if the task does not exist.
    fn find(&self, slug: &TaskSlug) -> Result<TaskSummary, TaskError>;
    /// What a board shows next to a task a caller already holds, such as
    /// one a command just changed.
    ///
    /// Whether an agent runs the task is asked first, and a task that
    /// waits on an agent or its pull request while no run holds it is read
    /// again: read before a run ended and asked about after, it would look
    /// left to nobody at a moment when the run had in fact moved it, such as
    /// a task read in review just before the run's watch merged it.
    fn summarise(&self, task: Task) -> Result<TaskSummary, TaskError>;
}

impl TaskListerApi for TaskLister {
    fn list(&self) -> Result<Vec<TaskSummary>, TaskError> {
        Ok(self
            .summarise_all(self.finder.list()?)?
            .into_iter()
            .filter(|summary| !summary.archived)
            .collect())
    }

    fn list_waiting_on_human(&self) -> Result<Vec<TaskSummary>, TaskError> {
        self.summarise_all(self.finder.list_waiting_on_human()?)
    }

    fn find(&self, slug: &TaskSlug) -> Result<TaskSummary, TaskError> {
        self.summarise(self.finder.find(slug)?)
    }

    fn summarise(&self, task: Task) -> Result<TaskSummary, TaskError> {
        let agent_running = self.locks.is_running(&task.slug)?;
        let task = if !agent_running && (task.waits_on_agent() || task.waits_on_pull_request()) {
            self.finder.find(&task.slug).unwrap_or(task)
        } else {
            task
        };
        Ok(TaskSummary {
            agent_running,
            agent_started_at: agent_running.then(|| task.agent_started_at()).flatten(),
            open_questions: self.count_open_questions(&task.slug)?,
            findings_awaiting_decision: self.count_findings_awaiting_decision(&task.slug)?,
            plan_progress: self.plan_progress(&task),
            archived: task.is_archived(self.clock.start_of_today()),
            attachments: self.attachment_names(&task.slug),
            task,
        })
    }
}

impl TaskLister {
    fn summarise_all(&self, tasks: Vec<Task>) -> Result<Vec<TaskSummary>, TaskError> {
        tasks.into_iter().map(|task| self.summarise(task)).collect()
    }

    fn count_open_questions(&self, slug: &TaskSlug) -> Result<usize, TaskError> {
        Ok(self
            .questions
            .list(slug)?
            .iter()
            .filter(|question| question.is_open())
            .count())
    }

    fn count_findings_awaiting_decision(&self, slug: &TaskSlug) -> Result<usize, TaskError> {
        Ok(self
            .findings
            .list(slug)?
            .iter()
            .filter(|finding| finding.awaits_decision())
            .count())
    }

    /// An attachments folder that cannot be read shows no images rather
    /// than failing the listing.
    fn attachment_names(&self, slug: &TaskSlug) -> Vec<AttachmentName> {
        self.attachments
            .list(slug)
            .map(|attachments| {
                attachments
                    .into_iter()
                    .map(|attachment| attachment.name)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Only a task in building has its task list read. A task list or a
    /// configuration that cannot be read shows no progress rather than
    /// failing the listing, which never needed them before.
    fn plan_progress(&self, task: &Task) -> Option<PlanProgress> {
        if task.phase != Phase::Building {
            return None;
        }
        self.plans
            .find(task, TASK_LIST)
            .ok()
            .flatten()
            .and_then(|file| PlanProgress::of(&file.content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::{idle, task_in, task_lister};

    /// A command's reply is summarised from the task the command holds,
    /// which a run that ended meanwhile may have moved on disk.
    #[test]
    fn it_should_read_again_only_a_task_left_to_an_agent_that_does_not_run() {
        let left_to_an_agent = task_in(Phase::Planning);
        let left_to_a_human = task_in(Phase::ReadyToBuild);
        let summaries: Vec<TaskSummary> = [
            (left_to_an_agent, task_in(Phase::ReadyToBuild)),
            (left_to_a_human.clone(), task_in(Phase::Building)),
        ]
        .into_iter()
        .map(|(held, on_disk)| {
            let dir = TestFactoryDir::new();
            task_lister(&dir, &[on_disk]).summarise(held).unwrap()
        })
        .collect();

        assert_eq!(
            summaries,
            vec![idle(task_in(Phase::ReadyToBuild)), idle(left_to_a_human)]
        );
    }

    /// A run's watch may merge a task in review between the task being read
    /// and its run lock being asked about.
    #[test]
    fn it_should_read_again_a_task_waiting_on_its_pull_request_that_no_run_holds() {
        let dir = TestFactoryDir::new();
        let in_review = Task {
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..task_in(Phase::Review)
        };
        assert!(in_review.waits_on_pull_request());

        let summary = task_lister(&dir, &[task_in(Phase::Closed)])
            .summarise(in_review)
            .unwrap();

        assert_eq!(summary, idle(task_in(Phase::Closed)));
    }

    /// The board lists every task of a project; a build's progress that
    /// cannot be read must not hide them.
    #[test]
    fn it_should_list_a_building_task_without_progress_if_the_config_cannot_be_read() {
        let dir = TestFactoryDir::new();
        std::fs::create_dir_all(dir.paths().home()).unwrap();
        std::fs::write(dir.paths().config_file(), "not toml =").unwrap();
        let building = Task {
            worktree_path: Some(dir.paths().root().display().to_string()),
            ..task_in(Phase::Building)
        };

        let summaries = task_lister(&dir, std::slice::from_ref(&building))
            .list()
            .unwrap();

        assert_eq!(summaries, vec![idle(building)]);
    }

    /// The board shows a task's images next to its title.
    #[test]
    fn it_should_list_a_task_with_the_names_of_its_images_in_the_order_attached() {
        let dir = TestFactoryDir::new();
        let task = task_in(Phase::Closed);
        let attachments = dir.paths().attachments_dir(&task.slug);
        std::fs::create_dir_all(&attachments).unwrap();
        std::fs::write(attachments.join("02-mockup.png"), b"png").unwrap();
        std::fs::write(attachments.join("01-bug.png"), b"png").unwrap();

        let summary = task_lister(&dir, std::slice::from_ref(&task))
            .find(&task.slug)
            .unwrap();

        let names: Vec<String> = summary
            .attachments
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(names, vec!["01-bug.png", "02-mockup.png"]);
    }
}
