use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::domain::task::waiting_for::WaitingFor;
use factory_core::views::config_view::ConfigView;
use factory_core::views::task_view::TaskView;

use super::{Scheduler, TaskKey};
use crate::events::EventKind;

impl Scheduler {
    /// How long a project's pull requests are left between two watches;
    /// None if its config cannot be read.
    pub(super) fn poll_of(&self, project: &ProjectSelector) -> Option<chrono::Duration> {
        let config = self.inner.api.query(project, Query::Config).ok()?;
        let config = ConfigView::try_from(config).ok()?;
        Some(chrono::Duration::seconds(
            i64::try_from(config.poll_secs).unwrap_or(i64::MAX),
        ))
    }

    /// Whether a task's pull request is due for a watch, no run holding
    /// it; if it is, it counts as watched now.
    pub(super) fn due(&self, key: &TaskKey, poll: chrono::Duration) -> bool {
        let now = self.now();
        let mut state = self.state();
        let due = !state.has_run(key)
            && !state.halted.contains(key)
            && (state.watched.get(key)).is_none_or(|last| now - *last >= poll);
        if due {
            state.watched.insert(key.clone(), now);
        }
        due
    }

    /// Watches a task's pull request and says what became of it: a
    /// failure is the task's problem, as a failed run's is.
    pub(super) fn watch(&self, project: &ProjectSelector, key: &TaskKey, before: &TaskView) {
        let command = Command::Watch {
            task: key.task.clone(),
        };
        let watched = (self.inner.api.execute(project, command)).and_then(TaskView::try_from);
        match watched {
            Ok(task) => {
                self.forget_problem(key);
                // Waiting for approval moves no `updated_at`, but it hands
                // the task to a person.
                let unchanged = task.updated_at == before.updated_at
                    && task.phase == before.phase
                    && task.waits_on == before.waits_on
                    && task.pull_request_status == before.pull_request_status;
                if unchanged {
                    return;
                }
                self.publish(key, EventKind::Changed);
                self.publish_wait(key, task.waits_on == WaitingFor::Human.as_str());
                if task.waits_on == WaitingFor::Agent.as_str() {
                    self.wake();
                }
            }
            Err(error) => {
                self.record_problem(project, key, error.message);
                self.publish(key, EventKind::Changed);
            }
        }
    }
}
