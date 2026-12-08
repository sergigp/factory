use std::sync::Arc;

use super::gate_checker::{GateChecker, GateCheckerApi};
use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::gate::gate_report::GateReport;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task_log::logged_check::LoggedCheck;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::repositories::github_pull_request_repository::PullRequestRepository;
use crate::infrastructure::shared::clock::Clock;
use crate::infrastructure::shared::task_lock::TaskLockRepository;

/// What `advance` did: where the task was, where it is now, and what the
/// gate found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advancement {
    pub from: Phase,
    pub task: Task,
    pub gate: GateReport,
}

#[derive(Clone)]
pub struct TaskAdvancer {
    finder: TaskFinder,
    tasks: Arc<dyn TaskRepository>,
    gate_checker: GateChecker,
    pull_requests: Arc<dyn PullRequestRepository>,
    task_log: Arc<dyn TaskLogRepository>,
    locks: Arc<dyn TaskLockRepository>,
    clock: Arc<dyn Clock>,
}

impl TaskAdvancer {
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        gate_checker: GateChecker,
        pull_requests: Arc<dyn PullRequestRepository>,
        task_log: Arc<dyn TaskLogRepository>,
        locks: Arc<dyn TaskLockRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            finder: TaskFinder::new(tasks.clone()),
            tasks,
            gate_checker,
            pull_requests,
            task_log,
            locks,
            clock,
        }
    }
}

pub trait TaskAdvancerApi: Send + Sync {
    /// Acts on the outcome reported for the task's phase. The gate is checked
    /// first when the outcome needs it: if it passes the task moves, if it
    /// fails the task stays and a round is counted, and past the cap the task
    /// is blocked. Holds the task's lock.
    fn advance(&self, slug: &TaskSlug) -> Result<Advancement, TaskError>;
    /// Advances as `advance` does, for a caller that holds the task's lock
    /// already: the lock is not reentrant.
    fn advance_held(&self, slug: &TaskSlug) -> Result<Advancement, TaskError>;
}

impl TaskAdvancerApi for TaskAdvancer {
    fn advance(&self, slug: &TaskSlug) -> Result<Advancement, TaskError> {
        let _lock = self.locks.acquire(slug)?;
        self.advance_held(slug)
    }

    fn advance_held(&self, slug: &TaskSlug) -> Result<Advancement, TaskError> {
        let task = self.finder.find(slug)?;
        let from = task.phase;
        let gate = self.check_gate(&task)?;
        self.log_gate(&task, &gate)?;
        let advanced = task.advance(&gate, self.clock.now())?;
        let advanced = self.attach_pull_request(from, advanced)?;
        self.tasks.save(&advanced)?;
        Ok(Advancement {
            from,
            task: advanced,
            gate,
        })
    }
}

impl TaskAdvancer {
    fn check_gate(&self, task: &Task) -> Result<GateReport, TaskError> {
        if task.requires_gate() {
            self.gate_checker.check(task)
        } else {
            Ok(GateReport::not_required())
        }
    }

    /// Writes the gate round to the task's factory log, if the move needed
    /// one, before the move it decides.
    fn log_gate(&self, task: &Task, gate: &GateReport) -> Result<(), TaskError> {
        if !task.requires_gate() {
            return Ok(());
        }
        let entry = TaskLogEntry {
            at: self.clock.now(),
            phase: task.phase,
            event: TaskLogEvent::Gate {
                passed: gate.passed(),
                checks: gate.checks.iter().map(LoggedCheck::from).collect(),
            },
        };
        Ok(self.task_log.append(&task.slug, &entry)?)
    }

    /// Publishing ends with an open pull request; the task remembers it.
    fn attach_pull_request(&self, from: Phase, task: Task) -> Result<Task, TaskError> {
        if from != Phase::Publishing || task.phase != Phase::Review {
            return Ok(task);
        }
        Ok(match self.pull_requests.find(&task.slug)? {
            Some(pull_request) => task.with_pull_request_url(pull_request.url),
            None => task,
        })
    }
}
