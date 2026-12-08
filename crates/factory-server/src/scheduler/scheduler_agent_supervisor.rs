use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use factory_core::domain::agent::session_at_work::SessionAtWork;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::agent_supervisor::AgentSupervisor;

use super::{Halt, Scheduler, TaskKey, nowhere};

/// The scheduler, as the core's supervisor of the agents. It is given the
/// scheduler once that exists: the scheduler is built on the API this
/// supervises. Until then it supervises nothing.
#[derive(Default)]
pub struct SchedulerAgentSupervisor {
    scheduler: OnceLock<Scheduler>,
    /// The halts of the tasks being cancelled, the latest last.
    halts: Mutex<HashMap<TaskKey, Vec<Halt>>>,
}

impl SchedulerAgentSupervisor {
    /// Supervises the agents `scheduler` drives. Only the first scheduler
    /// given is.
    pub fn supervise(&self, scheduler: Scheduler) {
        let _ = self.scheduler.set(scheduler);
    }
}

impl AgentSupervisor for SchedulerAgentSupervisor {
    fn find_session_at_work(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        let log =
            (self.scheduler.get()).and_then(|scheduler| scheduler.session_log(&key(project, task)));
        Ok(log.map(|log| SessionAtWork { log }))
    }

    fn halt(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()> {
        if let Some(scheduler) = self.scheduler.get() {
            let key = key(project, task);
            let halt = scheduler.halt(&key);
            self.halts().entry(key).or_default().push(halt);
        }
        Ok(())
    }

    fn find_stopped_session(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        let halts = self.halts();
        let stopped = (halts.get(&key(project, task)))
            .and_then(|halts| halts.last())
            .and_then(Halt::stopped)
            .map(|log| SessionAtWork {
                log: log.to_path_buf(),
            });
        Ok(stopped)
    }

    fn record_problem(&self, project: &str, task: &TaskSlug, problem: &str) -> anyhow::Result<()> {
        if let Some(scheduler) = self.scheduler.get() {
            let selector = nowhere().named(project);
            scheduler.record_problem(&selector, &key(project, task), problem.to_string());
        }
        Ok(())
    }

    /// Drops the task's latest halt, which lets it go.
    fn release(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()> {
        let key = key(project, task);
        let mut halts = self.halts();
        let released = halts.get_mut(&key).and_then(Vec::pop);
        if halts.get(&key).is_some_and(Vec::is_empty) {
            halts.remove(&key);
        }
        drop(halts);
        drop(released);
        Ok(())
    }
}

impl SchedulerAgentSupervisor {
    fn halts(&self) -> MutexGuard<'_, HashMap<TaskKey, Vec<Halt>>> {
        self.halts.lock().unwrap_or_else(|held| held.into_inner())
    }
}

fn key(project: &str, task: &TaskSlug) -> TaskKey {
    TaskKey {
        project: project.to_string(),
        task: task.to_string(),
    }
}
