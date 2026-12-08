use crate::domain::agent::session_at_work::SessionAtWork;
use crate::domain::task::task_slug::TaskSlug;

/// Whoever drives the agents of the factory's tasks on their own, such as
/// a server's scheduler: the session at work on a task, and holding a task
/// out of its runs while a human cancels it. A task is named by its
/// project's name and its slug.
pub trait AgentSupervisor: Send + Sync {
    /// The session at work on the task, if a run drives one.
    fn find_session_at_work(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>>;
    /// Holds the task out of every run until `release`: no run starts for
    /// it and its run starts no further agent. The session at work on it
    /// is stopped; returns once that session ended, or after a grace.
    fn halt(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()>;
    /// The session the task's `halt` stopped, while the task is halted.
    fn find_stopped_session(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>>;
    /// Gives the task a problem: no run starts for it until it changes.
    fn record_problem(&self, project: &str, task: &TaskSlug, problem: &str) -> anyhow::Result<()>;
    /// Lets a halted task go: runs may start for it again.
    fn release(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()>;
}

/// No one drives the agents: the command line on its own. No session is
/// at work, and there is nothing to halt.
pub struct NoAgentSupervisor;

impl AgentSupervisor for NoAgentSupervisor {
    fn find_session_at_work(
        &self,
        _project: &str,
        _task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        Ok(None)
    }

    fn halt(&self, _project: &str, _task: &TaskSlug) -> anyhow::Result<()> {
        Ok(())
    }

    fn find_stopped_session(
        &self,
        _project: &str,
        _task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        Ok(None)
    }

    fn record_problem(
        &self,
        _project: &str,
        _task: &TaskSlug,
        _problem: &str,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    fn release(&self, _project: &str, _task: &TaskSlug) -> anyhow::Result<()> {
        Ok(())
    }
}

/// A task of a project, as the in-memory supervisor keeps it.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisedTask {
    pub project: String,
    pub task: String,
}

/// A supervisor held in memory: the sessions at work it was given, the
/// tasks it holds halted, and the problems it recorded.
#[cfg(any(test, feature = "test-support"))]
#[derive(Default)]
pub struct InMemoryAgentSupervisor {
    at_work: std::sync::Mutex<Vec<(SupervisedTask, SessionAtWork)>>,
    halted: std::sync::Mutex<Vec<(SupervisedTask, Option<SessionAtWork>)>>,
    problems: std::sync::Mutex<Vec<(SupervisedTask, String)>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InMemoryAgentSupervisor {
    /// A session, logging to `log`, at work on the task.
    pub fn at_work(project: &str, task: &str, log: impl Into<std::path::PathBuf>) -> Self {
        let session = SessionAtWork { log: log.into() };
        Self {
            at_work: std::sync::Mutex::new(vec![(supervised(project, task), session)]),
            ..Self::default()
        }
    }

    /// The tasks halted and not released yet.
    pub fn halted(&self) -> Vec<SupervisedTask> {
        let halted = self.halted.lock().unwrap();
        halted.iter().map(|(task, _)| task.clone()).collect()
    }

    /// The sessions at work, the ones a halt stopped gone.
    pub fn sessions_at_work(&self) -> Vec<SessionAtWork> {
        let at_work = self.at_work.lock().unwrap();
        at_work.iter().map(|(_, session)| session.clone()).collect()
    }

    /// The problems recorded, in order, with their task.
    pub fn problems(&self) -> Vec<(SupervisedTask, String)> {
        self.problems.lock().unwrap().clone()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl AgentSupervisor for InMemoryAgentSupervisor {
    fn find_session_at_work(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        let key = supervised(project, task.as_str());
        let at_work = self.at_work.lock().unwrap();
        Ok(at_work
            .iter()
            .find(|(held, _)| *held == key)
            .map(|(_, session)| session.clone()))
    }

    fn halt(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()> {
        let key = supervised(project, task.as_str());
        let stopped = self.find_session_at_work(project, task)?;
        self.at_work
            .lock()
            .unwrap()
            .retain(|(held, _)| *held != key);
        self.halted.lock().unwrap().push((key, stopped));
        Ok(())
    }

    fn find_stopped_session(
        &self,
        project: &str,
        task: &TaskSlug,
    ) -> anyhow::Result<Option<SessionAtWork>> {
        let key = supervised(project, task.as_str());
        let halted = self.halted.lock().unwrap();
        Ok(halted
            .iter()
            .rev()
            .find(|(held, _)| *held == key)
            .and_then(|(_, stopped)| stopped.clone()))
    }

    fn record_problem(&self, project: &str, task: &TaskSlug, problem: &str) -> anyhow::Result<()> {
        let key = supervised(project, task.as_str());
        self.problems
            .lock()
            .unwrap()
            .push((key, problem.to_string()));
        Ok(())
    }

    fn release(&self, project: &str, task: &TaskSlug) -> anyhow::Result<()> {
        let key = supervised(project, task.as_str());
        let mut halted = self.halted.lock().unwrap();
        if let Some(at) = halted.iter().rposition(|(held, _)| *held == key) {
            halted.remove(at);
        }
        Ok(())
    }
}

#[cfg(any(test, feature = "test-support"))]
fn supervised(project: &str, task: &str) -> SupervisedTask {
    SupervisedTask {
        project: project.to_string(),
        task: task.to_string(),
    }
}
