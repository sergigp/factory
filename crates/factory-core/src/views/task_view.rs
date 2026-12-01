use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task::Task;
use crate::domain::task::task_summary::TaskSummary;

/// The narrowest the slug column of a task list gets.
const SLUG_COLUMN: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskView {
    pub slug: String,
    pub description: String,
    pub phase: String,
    pub blocked: Option<String>,
    pub failed_gates: u32,
    pub round_cap: Option<u32>,
    pub reported: Option<String>,
    pub pull_request_url: Option<String>,
    pub worktree: Option<String>,
    pub branch: Option<String>,
    /// Where the task's record, questions and verification report live.
    /// Only `factory status` fills it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_dir: Option<String>,
    /// The file with the instructions the phase's agent follows. Only
    /// `factory status` fills it in, for a phase where an agent works.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playbook: Option<String>,
    /// Why the phase has no usable playbook, so it cannot run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playbook_problem: Option<String>,
    /// Where the plan is, in the task's worktree, if the project says where
    /// its plans go. Only `factory status` fills it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// human, agent or nobody.
    pub waits_on: String,
    /// Whether an agent is working on the task right now. Only `factory
    /// list` and `factory status` fill it in.
    pub agent_running: bool,
    /// How many questions wait for a human. Only `factory list` and
    /// `factory status` fill it in.
    pub open_questions: usize,
    /// How many findings wait for a human's decision. Only `factory list`
    /// and `factory status` fill it in.
    pub findings_awaiting_decision: usize,
    pub note: Option<String>,
    /// What a human wrote, beyond their answers, when they last resumed the
    /// task in this phase.
    pub comment: Option<String>,
    /// The checks that failed the last time the gate was tried in this
    /// phase, if it has failed.
    pub failed_checks: Option<String>,
    pub next_steps: Vec<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskListView {
    pub tasks: Vec<TaskView>,
    /// Whether only the tasks waiting on a human were asked for, which
    /// changes what an empty list means.
    #[serde(skip)]
    pub waiting_only: bool,
}

impl From<Task> for TaskView {
    fn from(task: Task) -> Self {
        Self {
            next_steps: task.next_steps(),
            failed_checks: task.failed_checks(),
            branch: task.branch(),
            task_dir: None,
            playbook: None,
            playbook_problem: None,
            plan: None,
            waits_on: task.waits_on().to_string(),
            agent_running: false,
            open_questions: 0,
            findings_awaiting_decision: 0,
            slug: task.slug.to_string(),
            description: task.description.to_string(),
            phase: task.phase.to_string(),
            blocked: task.blocked,
            failed_gates: task.failed_gates,
            round_cap: task.phase.round_cap(),
            reported: task.reported.map(|report| report.outcome.to_string()),
            pull_request_url: task.pull_request_url,
            worktree: task.worktree_path,
            note: task.note,
            comment: task.comment,
            updated_at: task.updated_at.to_rfc3339(),
        }
    }
}

impl From<TaskSummary> for TaskView {
    fn from(summary: TaskSummary) -> Self {
        Self {
            agent_running: summary.agent_running,
            open_questions: summary.open_questions,
            findings_awaiting_decision: summary.findings_awaiting_decision,
            ..summary.task.into()
        }
    }
}

impl TaskListView {
    pub fn all(tasks: Vec<TaskSummary>) -> Self {
        Self {
            tasks: tasks.into_iter().map(TaskView::from).collect(),
            waiting_only: false,
        }
    }

    pub fn waiting(tasks: Vec<TaskSummary>) -> Self {
        Self {
            waiting_only: true,
            ..Self::all(tasks)
        }
    }
}

impl fmt::Display for TaskView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}  [{}]", self.slug, self.phase)?;
        writeln!(f, "  description:  {}", self.description)?;
        if let Some(note) = &self.note {
            writeln!(f, "  note:         {note}")?;
        }
        if let Some(comment) = &self.comment {
            writeln!(f, "  comment:      {comment}")?;
        }
        if let Some(reason) = &self.blocked {
            writeln!(f, "  blocked:      {reason}")?;
        }
        if let Some(outcome) = &self.reported {
            writeln!(f, "  reported:     {outcome}")?;
        }
        if let Some(cap) = self.round_cap {
            writeln!(
                f,
                "  failed gates: {} (a human is needed at {})",
                self.failed_gates,
                cap + 1
            )?;
        }
        if let Some(checks) = &self.failed_checks {
            writeln!(f, "  failed on:    {checks}")?;
        }
        if let Some(url) = &self.pull_request_url {
            writeln!(f, "  pull request: {url}")?;
        }
        if let Some(worktree) = &self.worktree {
            writeln!(f, "  worktree:     {worktree}")?;
        }
        if let Some(branch) = &self.branch {
            writeln!(f, "  branch:       {branch}")?;
        }
        if let Some(task_dir) = &self.task_dir {
            writeln!(f, "  task files:   {task_dir}")?;
        }
        if let Some(plan) = &self.plan {
            writeln!(f, "  plan:         {plan}")?;
        }
        if let Some(playbook) = &self.playbook {
            writeln!(f, "  playbook:     {playbook}")?;
        }
        if let Some(problem) = &self.playbook_problem {
            writeln!(f, "  playbook:     none, the phase cannot run: {problem}")?;
        }
        writeln!(f, "  waits on:     {}", self.waits_on)?;
        if self.agent_running {
            writeln!(f, "  agent:        running")?;
        }
        self.next_steps
            .iter()
            .try_for_each(|step| writeln!(f, "  next:         {step}"))
    }
}

impl fmt::Display for TaskListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.tasks.is_empty() && self.waiting_only {
            return writeln!(f, "no task is waiting on you");
        }
        if self.tasks.is_empty() {
            return writeln!(f, "no tasks; add one with `factory add \"<description>\"`");
        }
        let width = self
            .tasks
            .iter()
            .map(|task| task.slug.len())
            .max()
            .unwrap_or(0)
            .max(SLUG_COLUMN);
        self.tasks.iter().try_for_each(|task| {
            let running = task.agent_running.then(|| "agent running".to_string());
            let blocked = task
                .blocked
                .as_ref()
                .map(|reason| format!("blocked: {reason}"));
            let state = [running, blocked].into_iter().flatten().collect::<Vec<_>>();
            writeln!(
                f,
                "{:<width$} {:<22} {}",
                task.slug,
                task.phase,
                state.join(", ")
            )
        })
    }
}
