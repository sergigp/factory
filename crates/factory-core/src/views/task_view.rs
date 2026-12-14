use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task::Task;
use crate::domain::task::task_summary::TaskSummary;
use crate::views::attachment_view::AttachmentView;
use crate::views::branch_changes_view::BranchChangesView;
use crate::views::green_gate_view::GreenGateView;
use crate::views::micro_dollars;
use crate::views::next_step_view::next_step_commands;
use crate::views::phase_clock_view::PhaseClockView;
use crate::views::plan_gap_view::PlanGapView;
use crate::views::plan_progress_view::PlanProgressView;
use crate::views::pull_request_status_view::PullRequestStatusView;
use crate::views::route_view::RouteView;

/// The narrowest the slug column of a task list gets.
const SLUG_COLUMN: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskView {
    pub slug: String,
    /// The task's number in its project; none until it is numbered.
    #[serde(default)]
    pub number: Option<u32>,
    /// A short name made by the title agent; none until it is made.
    pub title: Option<String>,
    /// Whether the server's title agent is making the task's title now.
    /// Only the server fills it in.
    #[serde(default)]
    pub title_pending: bool,
    pub description: String,
    /// Whether its plan goes to building without approval.
    #[serde(default)]
    pub auto_build: bool,
    pub phase: String,
    pub blocked: Option<String>,
    pub failed_gates: u32,
    pub round_cap: Option<u32>,
    pub reported: Option<String>,
    pub pull_request_url: Option<String>,
    pub worktree: Option<String>,
    pub branch: Option<String>,
    /// The branch a cancel kept; absent unless cancelled from a phase with a
    /// worktree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_branch: Option<String>,
    /// Where the task's record, questions and verification report live.
    /// Only `factory status` fills it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_dir: Option<String>,
    /// The task's images, in the order attached. Only `factory status`
    /// fills it in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentView>>,
    /// The names of the task's images, in the order attached. `factory
    /// list` and `factory status` fill it in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachment_names: Vec<String>,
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
    /// Who makes the next move: a `NextMover` on the wire (human, agent,
    /// pull-request or nobody).
    pub waits_on: String,
    /// Whether an agent is working on the task right now. Only `factory
    /// list` and `factory status` fill it in.
    pub agent_running: bool,
    /// When the agent at work started its session, RFC 3339; only while an
    /// agent runs.
    pub agent_started_at: Option<String>,
    /// The time in the phase while not blocked; null where no agent works.
    #[serde(default)]
    pub phase_clock: Option<PhaseClockView>,
    /// Where a plan gap sent the task back from, and why, while it blocks
    /// the task; null otherwise.
    #[serde(default)]
    pub plan_gap: Option<PlanGapView>,
    /// How many questions wait for a human. Only `factory list` and
    /// `factory status` fill it in.
    pub open_questions: usize,
    /// How many findings wait for a human's decision. Only `factory list`
    /// and `factory status` fill it in.
    pub findings_awaiting_decision: usize,
    /// Checklist tasks done in the plan's `tasks.md`; null unless building.
    #[serde(default)]
    pub plan_progress: Option<PlanProgressView>,
    /// Closed or cancelled before the last 7 days.
    #[serde(default)]
    pub archived: bool,
    pub note: Option<String>,
    /// What a human wrote, beyond their answers, when they last resumed the
    /// task in this phase.
    pub comment: Option<String>,
    /// The checks that failed the last time the gate was tried in this
    /// phase, if it has failed.
    pub failed_checks: Option<String>,
    /// Why the task's last run from the queue did not start or failed, as
    /// the scheduler recorded it. Only the server fills it in.
    pub problem: Option<String>,
    pub next_steps: Vec<String>,
    pub updated_at: String,
    /// Whether the pull request merges alone, and why not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<RouteView>,
    /// The highest complexity ever reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complexity: Option<String>,
    #[serde(default)]
    pub revise_rounds: u32,
    /// The revise rounds allowed before the task waits for a person; only
    /// in review and revise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_round_cap: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revise_reasons: Vec<String>,
    /// What a task in review waits for: checks, mergeability or approval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<String>,
    /// How many comments of the pull request wait for an outcome.
    #[serde(default)]
    pub comments_waiting: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_up_of: Option<String>,
    /// The pull request as the last watch read it; null until watched.
    #[serde(default)]
    pub pull_request_status: Option<PullRequestStatusView>,
    /// What the branch changes against its base; only the status reads it.
    #[serde(default)]
    pub changes: Option<BranchChangesView>,
    /// The log of the session the server's scheduler has at work; null
    /// otherwise.
    #[serde(default)]
    pub current_log: Option<String>,
    /// The task's cost in dollars; null while its record has no usage.
    #[serde(default, with = "micro_dollars::option")]
    pub cost_usd: Option<u64>,
    /// The last gate that passed with its commands. Only `factory status`
    /// fills it in.
    #[serde(default)]
    pub green_gate: Option<GreenGateView>,
    /// Whether a gate or `factory heavy` of the task waits for a
    /// heavy-work slot. Only `factory status` fills it in.
    #[serde(default)]
    pub queued_for_slot: bool,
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
        let complexity = task
            .highest_complexity()
            .map(|complexity| complexity.as_str().to_string());
        Self {
            route: task.route.clone().map(RouteView::from),
            complexity,
            revise_rounds: task.revise_rounds,
            review_round_cap: None,
            revise_reasons: task
                .revise_reasons
                .iter()
                .map(|reason| reason.as_str().to_string())
                .collect(),
            waiting_for: task.review_wait.map(|wait| wait.as_str().to_string()),
            comments_waiting: 0,
            follow_up_of: task.follow_up_of.as_ref().map(ToString::to_string),
            pull_request_status: task
                .pull_request_status
                .clone()
                .map(PullRequestStatusView::from),
            changes: None,
            green_gate: None,
            queued_for_slot: false,
            current_log: None,
            cost_usd: task.usage.map(|usage| usage.cost_micros()),
            next_steps: next_step_commands(&task.next_steps()),
            failed_checks: task.failed_checks(),
            problem: None,
            branch: task.branch(),
            kept_branch: task.kept_branch(),
            task_dir: None,
            attachments: None,
            attachment_names: Vec::new(),
            playbook: None,
            playbook_problem: None,
            plan: None,
            waits_on: task.next_mover().to_string(),
            agent_running: false,
            agent_started_at: None,
            phase_clock: task.phase_clock().map(PhaseClockView::from),
            plan_gap: task.plan_gap().map(PlanGapView::from),
            open_questions: 0,
            findings_awaiting_decision: 0,
            plan_progress: None,
            archived: false,
            slug: task.slug.to_string(),
            number: task.number.map(|number| number.value()),
            title: task.title.map(|title| title.to_string()),
            title_pending: false,
            description: task.description.to_string(),
            auto_build: task.auto_build,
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
            agent_started_at: summary.agent_started_at.map(|at| at.to_rfc3339()),
            open_questions: summary.open_questions,
            findings_awaiting_decision: summary.findings_awaiting_decision,
            plan_progress: summary.plan_progress.map(PlanProgressView::from),
            archived: summary.archived,
            attachment_names: summary
                .attachments
                .iter()
                .map(ToString::to_string)
                .collect(),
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
        if let Some(title) = &self.title {
            writeln!(f, "  title:        {title}")?;
        }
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
        self.attachments
            .iter()
            .flatten()
            .try_for_each(|attachment| writeln!(f, "  attachment:   {}", attachment.path))?;
        if let Some(plan) = &self.plan {
            writeln!(f, "  plan:         {plan}")?;
        }
        if let Some(playbook) = &self.playbook {
            writeln!(f, "  playbook:     {playbook}")?;
        }
        if let Some(problem) = &self.playbook_problem {
            writeln!(f, "  playbook:     none, the phase cannot run: {problem}")?;
        }
        if let Some(route) = &self.route {
            match route.reasons.is_empty() {
                true => writeln!(f, "  route:        {}", route.kind)?,
                false => writeln!(
                    f,
                    "  route:        {} ({})",
                    route.kind,
                    route.reasons.join("; ")
                )?,
            }
        }
        if let Some(wait) = &self.waiting_for {
            writeln!(f, "  waiting for:  {wait}")?;
        }
        writeln!(f, "  waits on:     {}", self.waits_on)?;
        match (self.agent_running, &self.agent_started_at) {
            (true, Some(at)) => writeln!(f, "  agent:        running since {at}")?,
            (true, None) => writeln!(f, "  agent:        running")?,
            (false, _) => {}
        }
        if let Some(problem) = &self.problem {
            writeln!(f, "  problem:      {problem}")?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::test_support::task_in;

    #[test]
    fn it_should_show_only_what_a_task_has() {
        let view = TaskView {
            branch: None,
            round_cap: None,
            next_steps: vec![],
            ..task()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]\n\
             \x20 description:  Add due dates\n\
             \x20 waits on:     agent\n"
        );
    }

    #[test]
    fn it_should_show_the_route_and_what_review_waits_for() {
        let view = TaskView {
            phase: "review".to_string(),
            branch: None,
            round_cap: None,
            next_steps: vec![],
            waits_on: "human".to_string(),
            route: Some(RouteView {
                kind: "human".to_string(),
                reasons: vec!["touches migrations/0003_due.sql (migrations/**)".to_string()],
                set_by_person: false,
            }),
            waiting_for: Some("approval".to_string()),
            ..task()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [review]\n\
             \x20 description:  Add due dates\n\
             \x20 route:        human (touches migrations/0003_due.sql (migrations/**))\n\
             \x20 waiting for:  approval\n\
             \x20 waits on:     human\n"
        );
    }

    #[test]
    fn it_should_show_the_title_before_the_description() {
        let views = [Some("Due dates for todos".to_string()), None].map(|title| {
            TaskView {
                title,
                branch: None,
                round_cap: None,
                next_steps: vec![],
                ..task()
            }
            .to_string()
        });

        assert_eq!(
            views,
            [
                "add-due-dates  [building]\n\
                 \x20 title:        Due dates for todos\n\
                 \x20 description:  Add due dates\n\
                 \x20 waits on:     agent\n",
                "add-due-dates  [building]\n\
                 \x20 description:  Add due dates\n\
                 \x20 waits on:     agent\n",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_show_the_problem_line_in_the_task_status() {
        let view = TaskView {
            branch: None,
            round_cap: None,
            next_steps: vec![],
            problem: Some("task 'add-due-dates' has no worktree to work in".to_string()),
            ..task()
        };
        let unset = serde_json::to_value(TaskView {
            problem: None,
            ..task()
        })
        .unwrap();

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]\n\
             \x20 description:  Add due dates\n\
             \x20 waits on:     agent\n\
             \x20 problem:      task 'add-due-dates' has no worktree to work in\n"
        );
        assert_eq!(unset.get("problem"), Some(&serde_json::Value::Null));
    }

    #[test]
    fn it_should_show_running_since_in_the_status_text() {
        let view = TaskView {
            branch: None,
            round_cap: None,
            next_steps: vec![],
            agent_running: true,
            agent_started_at: Some("2026-12-03T18:02:00+00:00".to_string()),
            ..task()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]\n\
             \x20 description:  Add due dates\n\
             \x20 waits on:     agent\n\
             \x20 agent:        running since 2026-12-03T18:02:00+00:00\n"
        );
    }

    #[test]
    fn it_should_show_everything_a_task_has() {
        let view = TaskView {
            note: Some("built".to_string()),
            comment: Some("use chrono".to_string()),
            blocked: Some("the round cap is reached".to_string()),
            reported: Some("done".to_string()),
            failed_gates: 2,
            failed_checks: Some("test, lint".to_string()),
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            worktree: Some("/worktrees/add-due-dates".to_string()),
            branch: Some("add-due-dates".to_string()),
            task_dir: Some("/home/me/.factory/todo-cli/tasks/add-due-dates".to_string()),
            plan: Some("openspec/changes/add-due-dates".to_string()),
            playbook: Some("/home/me/.factory/playbooks/building.md".to_string()),
            agent_running: true,
            agent_started_at: None,
            waits_on: "human".to_string(),
            next_steps: vec![
                "factory answer add-due-dates \"<comment>\"".to_string(),
                "factory cancel add-due-dates".to_string(),
            ],
            ..task()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]\n\
             \x20 description:  Add due dates\n\
             \x20 note:         built\n\
             \x20 comment:      use chrono\n\
             \x20 blocked:      the round cap is reached\n\
             \x20 reported:     done\n\
             \x20 failed gates: 2 (a human is needed at 3)\n\
             \x20 failed on:    test, lint\n\
             \x20 pull request: https://example.test/pr/1\n\
             \x20 worktree:     /worktrees/add-due-dates\n\
             \x20 branch:       add-due-dates\n\
             \x20 task files:   /home/me/.factory/todo-cli/tasks/add-due-dates\n\
             \x20 plan:         openspec/changes/add-due-dates\n\
             \x20 playbook:     /home/me/.factory/playbooks/building.md\n\
             \x20 waits on:     human\n\
             \x20 agent:        running\n\
             \x20 next:         factory answer add-due-dates \"<comment>\"\n\
             \x20 next:         factory cancel add-due-dates\n"
        );
    }

    #[test]
    fn it_should_show_an_attachment_line_per_image_after_the_task_files() {
        let image = |name: &str| AttachmentView {
            name: name.to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: format!("/home/me/.factory/todo-cli/tasks/add-due-dates/attachments/{name}"),
        };
        let views = [
            Some(vec![image("01-bug.png"), image("02-mockup.png")]),
            Some(vec![]),
            None,
        ]
        .map(|attachments| {
            TaskView {
                branch: None,
                round_cap: None,
                next_steps: vec![],
                task_dir: Some("/home/me/.factory/todo-cli/tasks/add-due-dates".to_string()),
                plan: Some("openspec/changes/add-due-dates".to_string()),
                attachments,
                ..task()
            }
            .to_string()
        });

        let without = "add-due-dates  [building]\n\
                       \x20 description:  Add due dates\n\
                       \x20 task files:   /home/me/.factory/todo-cli/tasks/add-due-dates\n\
                       \x20 plan:         openspec/changes/add-due-dates\n\
                       \x20 waits on:     agent\n";
        assert_eq!(
            views,
            [
                "add-due-dates  [building]\n\
                 \x20 description:  Add due dates\n\
                 \x20 task files:   /home/me/.factory/todo-cli/tasks/add-due-dates\n\
                 \x20 attachment:   /home/me/.factory/todo-cli/tasks/add-due-dates/attachments/01-bug.png\n\
                 \x20 attachment:   /home/me/.factory/todo-cli/tasks/add-due-dates/attachments/02-mockup.png\n\
                 \x20 plan:         openspec/changes/add-due-dates\n\
                 \x20 waits on:     agent\n",
                without,
                without,
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_say_why_a_phase_cannot_run_without_a_playbook() {
        let view = TaskView {
            branch: None,
            round_cap: None,
            next_steps: vec![],
            playbook_problem: Some("no playbook declared for building".to_string()),
            ..task()
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building]\n\
             \x20 description:  Add due dates\n\
             \x20 playbook:     none, the phase cannot run: no playbook declared for building\n\
             \x20 waits on:     agent\n"
        );
    }

    #[test]
    fn it_should_list_tasks_in_columns_with_their_state() {
        let view = TaskListView {
            tasks: vec![
                TaskView {
                    agent_running: true,
                    agent_started_at: None,
                    blocked: Some("a question".to_string()),
                    ..task()
                },
                TaskView {
                    slug: "json-output".to_string(),
                    phase: "verification".to_string(),
                    agent_running: true,
                    agent_started_at: None,
                    ..task()
                },
                TaskView {
                    slug: "undo".to_string(),
                    phase: "backlog".to_string(),
                    ..task()
                },
            ],
            waiting_only: false,
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates                    building               agent running, blocked: a question\n\
             json-output                      verification           agent running\n\
             undo                             backlog                \n"
        );
    }

    #[test]
    fn it_should_widen_the_slug_column_to_the_longest_slug() {
        let view = TaskListView {
            tasks: vec![
                TaskView {
                    slug: "add-due-dates-and-reminders-to-every-todo".to_string(),
                    ..task()
                },
                task(),
            ],
            waiting_only: false,
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates-and-reminders-to-every-todo building               \n\
             add-due-dates                             building               \n"
        );
    }

    #[test]
    fn it_should_say_what_an_empty_list_means() {
        let views = [false, true].map(|waiting_only| {
            TaskListView {
                tasks: vec![],
                waiting_only,
            }
            .to_string()
        });

        assert_eq!(
            views,
            [
                "no tasks; add one with `factory add \"<description>\"`\n",
                "no task is waiting on you\n",
            ]
            .map(String::from)
        );
    }

    fn task() -> TaskView {
        TaskView::from(task_in(Phase::Building))
    }
}
