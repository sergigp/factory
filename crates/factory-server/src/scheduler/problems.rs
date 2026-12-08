use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::task::errors::TaskError;
use factory_core::domain::task::waiting_for::WaitingFor;
use factory_core::views::project_board_view::ProjectBoardView;
use factory_core::views::readiness_view::ReadinessView;
use factory_core::views::task_view::TaskView;

use super::run::Starting;
use super::task_key::key;
use super::{Scheduler, TaskKey};

/// Why a task's last run did not start, or ended in an error.
pub(super) struct Problem {
    /// When it was recorded, among the problems.
    pub(super) recorded: u64,
    /// The task's last change when the run failed. The scheduler tries
    /// again once the task changes. Unknown if the task could not be read
    /// then: it is the one the next reading of the tasks finds.
    pub(super) updated_at: Option<String>,
    pub(super) message: String,
}

impl Scheduler {
    pub(super) fn board_with_problems(&self, board: ProjectBoardView) -> ProjectBoardView {
        let name = board.name.clone();
        ProjectBoardView {
            tasks: (board.tasks.into_iter())
                .map(|task| self.with_problem(&name, task))
                .collect(),
            ..board
        }
    }

    /// The task with the problem of its last run, if it is still as that
    /// run left it, or else, for a task that waits on an agent none runs,
    /// why its project is not ready, as the last pass found it.
    pub(super) fn with_problem(&self, project: &str, task: TaskView) -> TaskView {
        let mut state = self.state();
        let recorded = (state.problems.get_mut(&key(project, &task.slug))).and_then(|problem| {
            problem
                .holds(&task.updated_at)
                .then(|| problem.message.clone())
        });
        let problem = recorded.or_else(|| {
            (state.readiness.get(project))
                .filter(|_| task.waits_on == WaitingFor::Agent.as_str() && !task.agent_running)
                .and_then(|readiness| not_ready_message(project, readiness))
        });
        let current_log = state
            .runs
            .iter()
            .find(|run| run.key == key(project, &task.slug))
            .and_then(|run| run.log.as_ref())
            .and_then(|log| log.file_name())
            .map(|name| name.to_string_lossy().into_owned());
        drop(state);
        TaskView {
            problem,
            current_log,
            ..task
        }
    }

    pub(super) fn forget_problems(&self, project: Option<&str>) {
        self.state()
            .problems
            .retain(|task, _| project.is_some_and(|project| task.project != project));
    }

    /// A task another run holds has no problem, and neither has one whose
    /// agent was stopped with the server or for its cancel, nor one of a
    /// project that is not ready: its readiness says when it is started
    /// again. The task is read before the problem is recorded, so a reading
    /// of the tasks made after it finds the task as the run left it. Says
    /// whether a problem was recorded.
    pub(super) fn remember_problem(&self, starting: &Starting, error: &ApiError) -> bool {
        let stopped = {
            let state = self.state();
            state.stopping || state.run(&starting.key).is_some_and(|run| run.halted)
        };
        let expected = matches!(
            error.code,
            ErrorCode::AlreadyRunning | ErrorCode::ProjectNotReady
        );
        if expected || stopped {
            return false;
        }
        self.record_problem(&starting.project, &starting.key, error.message.clone());
        true
    }

    /// Records `message` as the task's problem, with the task's
    /// `updated_at` as read now.
    pub(super) fn record_problem(&self, project: &ProjectSelector, key: &TaskKey, message: String) {
        let status = Query::Status {
            task: key.task.clone(),
        };
        let updated_at = match self.inner.api.query(project, status) {
            Ok(reply) => TaskView::try_from(reply).ok().map(|task| task.updated_at),
            Err(_) => None,
        };
        let mut state = self.state();
        state.recorded += 1;
        let problem = Problem {
            recorded: state.recorded,
            updated_at,
            message,
        };
        state.problems.insert(key.clone(), problem);
    }

    pub(super) fn forget_problem(&self, key: &TaskKey) {
        self.state().problems.remove(key);
    }
}

impl Problem {
    /// Whether the task, last changed at `updated_at`, is as the failed
    /// run left it. A problem that does not know how the run left the task
    /// takes it as it is read now, the first time.
    pub(super) fn holds(&mut self, updated_at: &str) -> bool {
        let failed_at = self
            .updated_at
            .get_or_insert_with(|| updated_at.to_string());
        failed_at == updated_at
    }
}

/// Why nothing starts in a project that is not ready, as a run would be
/// refused: `None` for a ready one.
pub(super) fn not_ready_message(project: &str, readiness: &ReadinessView) -> Option<String> {
    (!readiness.ready).then(|| {
        TaskError::ProjectNotReady {
            project: project.to_string(),
            missing: readiness.missing.join("; "),
        }
        .to_string()
    })
}
