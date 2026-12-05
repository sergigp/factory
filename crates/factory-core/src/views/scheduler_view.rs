use std::fmt;

use serde::{Deserialize, Serialize};

use crate::views::claude_usage_view::ClaudeUsageView;

/// A task an agent is working on, started by the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningTaskView {
    pub project: String,
    pub task: String,
    /// The name of the log of the session at work, among the task's logs.
    /// Absent between two sessions, while the factory checks a gate.
    pub log: Option<String>,
}

/// A task that waits for an agent and has none yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedTaskView {
    pub project: String,
    pub task: String,
    /// Since when it waits: the last time the task changed.
    pub waiting_since: String,
    /// Whether the scheduler is paused for it, so it is not started.
    pub paused: bool,
    /// Why its agent could not be started or ended in an error. The
    /// scheduler leaves the task alone until it changes, or until `run` or
    /// `resume` asks again.
    pub problem: Option<String>,
}

/// What the server's scheduler is doing: whether it starts agents, the
/// ones at work and the tasks that wait for one, in the order they will
/// be started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerView {
    /// How many agents the scheduler starts at once.
    pub max_agents: usize,
    /// Whether it is paused for every project.
    pub paused: bool,
    /// The projects it is paused for, by name.
    pub paused_projects: Vec<String>,
    /// Until when no agent starts from the queue, as RFC 3339 UTC with `Z`:
    /// Claude's usage limit was reached. None when it was not, or it reset.
    #[serde(default)]
    pub usage_limit_resets_at: Option<String>,
    /// Claude's five-hour usage as the agents' logs last said it, until it resets.
    #[serde(default)]
    pub claude_usage: Option<ClaudeUsageView>,
    pub running: Vec<RunningTaskView>,
    pub queue: Vec<QueuedTaskView>,
}

impl fmt::Display for SchedulerView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.paused, self.paused_projects.is_empty()) {
            (true, _) => writeln!(f, "scheduler:  paused")?,
            (false, true) => writeln!(f, "scheduler:  running")?,
            (false, false) => writeln!(
                f,
                "scheduler:  running, paused for {}",
                self.paused_projects.join(", ")
            )?,
        }
        if let Some(resets_at) = &self.usage_limit_resets_at {
            writeln!(
                f,
                "limit:      the Claude usage limit was reached; agents start again at {resets_at}"
            )?;
        }
        writeln!(
            f,
            "agents:     {} at work, {} at once",
            self.running.len(),
            self.max_agents
        )?;
        self.running
            .iter()
            .try_for_each(|run| writeln!(f, "  running:  {}/{}", run.project, run.task))?;
        self.queue.iter().try_for_each(|queued| {
            let state = match (&queued.problem, queued.paused) {
                (Some(problem), _) => format!("  not started: {problem}"),
                (None, true) => "  paused".to_string(),
                (None, false) => String::new(),
            };
            writeln!(f, "  waiting:  {}/{}{state}", queued.project, queued.task)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_what_runs_and_what_waits() {
        let view = SchedulerView {
            max_agents: 3,
            paused: false,
            paused_projects: vec!["api".to_string()],
            usage_limit_resets_at: None,
            claude_usage: None,
            running: vec![RunningTaskView {
                project: "todo-cli".to_string(),
                task: "add-due-dates".to_string(),
                log: Some("20260101T000000Z-building.jsonl".to_string()),
            }],
            queue: vec![
                queued("todo-cli", "json-output", false, None),
                queued("api", "fix-login", true, None),
                queued("todo-cli", "undo", false, Some("no playbook declared")),
            ],
        };

        assert_eq!(
            view.to_string(),
            "scheduler:  running, paused for api\n\
             agents:     1 at work, 3 at once\n\
             \x20 running:  todo-cli/add-due-dates\n\
             \x20 waiting:  todo-cli/json-output\n\
             \x20 waiting:  api/fix-login  paused\n\
             \x20 waiting:  todo-cli/undo  not started: no playbook declared\n"
        );
    }

    #[test]
    fn it_should_say_the_scheduler_is_paused() {
        let view = SchedulerView {
            max_agents: 3,
            paused: true,
            paused_projects: vec![],
            usage_limit_resets_at: None,
            claude_usage: None,
            running: vec![],
            queue: vec![],
        };

        assert_eq!(
            view.to_string(),
            "scheduler:  paused\nagents:     0 at work, 3 at once\n"
        );
    }

    #[test]
    fn it_should_say_the_scheduler_runs_for_every_project() {
        let view = SchedulerView {
            max_agents: 3,
            paused: false,
            paused_projects: vec![],
            usage_limit_resets_at: None,
            claude_usage: None,
            running: vec![],
            queue: vec![],
        };

        assert_eq!(
            view.to_string(),
            "scheduler:  running\nagents:     0 at work, 3 at once\n"
        );
    }

    #[test]
    fn it_should_say_until_when_the_scheduler_waits_for_the_usage_limit() {
        let view = SchedulerView {
            max_agents: 3,
            paused: false,
            paused_projects: vec![],
            usage_limit_resets_at: Some("2026-12-04T19:30:00Z".to_string()),
            claude_usage: None,
            running: vec![],
            queue: vec![],
        };

        assert_eq!(
            view.to_string(),
            "scheduler:  running\n\
             limit:      the Claude usage limit was reached; agents start again at \
             2026-12-04T19:30:00Z\n\
             agents:     0 at work, 3 at once\n"
        );
    }

    fn queued(project: &str, task: &str, paused: bool, problem: Option<&str>) -> QueuedTaskView {
        QueuedTaskView {
            project: project.to_string(),
            task: task.to_string(),
            waiting_since: "2026-01-01T00:00:00+00:00".to_string(),
            paused,
            problem: problem.map(String::from),
        }
    }
}
