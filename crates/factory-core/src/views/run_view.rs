use std::fmt;

use serde::Serialize;

use super::task_view::TaskView;
use crate::domain::agent::phase_run::PhaseRun;
use crate::domain::agent::task_run::TaskRun;

/// One phase an agent was started for, and where it left the task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PhaseRunView {
    pub phase: String,
    /// How the agent's session ended, or that none was started.
    pub agent: String,
    pub log: Option<String>,
    /// The phase the task was in afterwards.
    pub to: String,
    pub blocked: Option<String>,
}

/// What `factory run` did: the phases it ran, and the task where it stopped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunView {
    pub phases: Vec<PhaseRunView>,
    pub task: TaskView,
}

/// What `factory run` did without a task: one run per task that waited on
/// an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct RunListView {
    pub runs: Vec<RunView>,
}

impl From<&PhaseRun> for PhaseRunView {
    fn from(run: &PhaseRun) -> Self {
        Self {
            phase: run.phase.to_string(),
            agent: run
                .exit
                .map(|exit| exit.to_string())
                .unwrap_or_else(|| "no agent was started".to_string()),
            log: run.log.as_ref().map(|log| log.display().to_string()),
            to: run.task.phase.to_string(),
            blocked: run.task.blocked.clone(),
        }
    }
}

impl From<TaskRun> for RunView {
    fn from(run: TaskRun) -> Self {
        Self {
            phases: run.phases.iter().map(PhaseRunView::from).collect(),
            task: run.task.into(),
        }
    }
}

impl From<Vec<TaskRun>> for RunListView {
    fn from(runs: Vec<TaskRun>) -> Self {
        Self {
            runs: runs.into_iter().map(RunView::from).collect(),
        }
    }
}

impl fmt::Display for PhaseRunView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.phase, self.agent)?;
        match &self.blocked {
            Some(reason) => writeln!(f, "; blocked: {reason}"),
            None if self.to != self.phase => writeln!(f, "; moved to {}", self.to),
            None => writeln!(f, "; still in {}", self.to),
        }
    }
}

/// The phases are told as they happen, so only where the task stopped is
/// left to show.
impl fmt::Display for RunView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.phases.is_empty() {
            writeln!(f, "nothing to run: the next move is not an agent's")?;
        }
        write!(f, "{}", self.task)
    }
}

impl fmt::Display for RunListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.runs.is_empty() {
            return writeln!(f, "nothing to run: no task waits on an agent");
        }
        let shown: Vec<String> = self.runs.iter().map(|run| run.task.to_string()).collect();
        write!(f, "{}", shown.join("\n"))
    }
}
