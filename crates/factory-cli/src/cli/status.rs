use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::outcome_line::heading;
use super::relative_time::{ago, parse, span};
use super::style::Tone;
use super::waiting_label::painted_label;
use factory_core::api::query::Query;
use factory_core::views::finding_view::{FindingListView, FindingView};
use factory_core::views::micro_dollars::dollars_text;
use factory_core::views::question_view::{QuestionListView, QuestionView};
use factory_core::views::task_view::TaskView;
use factory_core::views::timeline_view::{TimelineEntryView, TimelineView};

/// What `status` adds to the short text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusDetail {
    pub full: bool,
    pub cost: bool,
}

/// What the short status is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub task: TaskView,
    /// The questions that wait for an answer.
    pub questions: Vec<QuestionView>,
    /// The findings that wait for a decision.
    pub findings: Vec<FindingView>,
    pub timeline: TimelineView,
}

/// How many lines of the description the short status shows.
const DESCRIPTION_LINES: usize = 3;
/// How many timeline entries the short status shows.
const ACTIVITY_ENTRIES: usize = 5;
/// The verbs only agents use.
const AGENT_VERBS: [&str; 5] = ["report", "gate", "advance", "instructions", "comment"];

pub fn run(client: &Client, task: String) -> Result<TaskView, CliError> {
    client.query(Query::Status { task })
}

/// The task, what waits for its human, and what happened to it.
pub fn report(client: &Client, task: String) -> Result<StatusReport, CliError> {
    let view: TaskView = client.query(Query::Status { task: task.clone() })?;
    let timeline = client.query(Query::Timeline { task: task.clone() })?;
    let questions = match view.open_questions {
        0 => vec![],
        _ => {
            let list: QuestionListView = client.query(Query::QuestionList {
                task: task.clone(),
                open: true,
            })?;
            list.questions
        }
    };
    let findings = match view.findings_awaiting_decision {
        0 => vec![],
        _ => {
            let list: FindingListView = client.query(Query::FindingList {
                task,
                markdown: false,
            })?;
            list.findings
                .into_iter()
                .filter(|finding| finding.status == "needs-decision")
                .collect()
        }
    };
    Ok(StatusReport {
        task: view,
        questions,
        findings,
        timeline,
    })
}

/// The short status, and with `detail` what `--full` and `--cost` add.
pub fn text(report: &StatusReport, detail: StatusDetail, console: &Console) -> String {
    let style = &console.style;
    let task = &report.task;
    let mut lines: Vec<String> = Vec::new();
    lines.extend(style.wrap(2, &heading(task)));
    lines.push(format!("{} · {}", task.phase, painted_label(task, console)));
    if builds_by_itself(task) {
        lines.push("auto build: builds once the plan is ready, without approval".to_string());
    }
    if task.queued_for_slot {
        lines.push("waiting for a heavy-work slot".to_string());
    }
    if let Some(reason) = &task.blocked {
        lines.extend(
            style
                .wrap(9, &format!("blocked: {reason}"))
                .iter()
                .map(|line| style.paint(Tone::Failure, line)),
        );
    }
    if let Some(url) = &task.pull_request_url {
        lines.push(format!("PR: {url}"));
    }
    if !detail.full {
        lines.push(String::new());
        lines.extend(description_head(task, console));
    }
    lines.extend(open_lines(report, console));
    lines.extend(activity_lines(report, console));
    let next = next_commands(task);
    if !next.is_empty() {
        lines.push("next:".to_string());
        lines.extend(next.into_iter().map(|command| format!("  {command}")));
    }
    if detail.full {
        lines.extend(full_lines(task, console));
    }
    if detail.cost {
        lines.extend(cost_lines(&report.timeline));
    }
    lines.into_iter().map(|line| line + "\n").collect()
}

/// Whether an auto-build task still has its plan to get through.
fn builds_by_itself(task: &TaskView) -> bool {
    task.auto_build && matches!(task.phase.as_str(), "backlog" | "planning")
}

fn description_head(task: &TaskView, console: &Console) -> Vec<String> {
    let all: Vec<&str> = task.description.lines().collect();
    let mut lines: Vec<String> = all
        .iter()
        .take(DESCRIPTION_LINES)
        .flat_map(|line| {
            let wrapped = console.style.wrap(0, line);
            if wrapped.is_empty() {
                vec![String::new()]
            } else {
                wrapped
            }
        })
        .collect();
    if all.len() > DESCRIPTION_LINES {
        lines.push("…".to_string());
    }
    lines
}

fn open_lines(report: &StatusReport, console: &Console) -> Vec<String> {
    let items: Vec<(&str, &str)> = report
        .questions
        .iter()
        .map(|question| (question.id.as_str(), question.question.as_str()))
        .chain(
            report
                .findings
                .iter()
                .map(|finding| (finding.id.as_str(), finding.summary.as_str())),
        )
        .collect();
    if items.is_empty() {
        return vec![];
    }
    let id_width = items.iter().map(|(id, _)| id.len()).max().unwrap_or(0);
    let mut lines = vec!["open:".to_string()];
    for (id, text) in items {
        lines.extend(
            console
                .style
                .wrap_after(&format!("  {id:<id_width$}  "), 4 + id_width, text),
        );
    }
    lines
}

fn activity_lines(report: &StatusReport, console: &Console) -> Vec<String> {
    let entries = &report.timeline.entries;
    let shown = &entries[entries.len().saturating_sub(ACTIVITY_ENTRIES)..];
    if shown.is_empty() {
        return vec![];
    }
    let rows: Vec<(String, String, bool)> = shown
        .iter()
        .map(|entry| {
            let (at, phase, what, failed) = describe(entry);
            let when = parse(&at).map_or(at, |at| ago(at, console.clock.as_ref()));
            (when, format!("{phase}: {what}"), failed)
        })
        .collect();
    let time_width = rows
        .iter()
        .map(|(when, _, _)| when.chars().count())
        .max()
        .unwrap_or(0);
    let mut lines = vec!["activity:".to_string()];
    for (when, text, failed) in rows {
        let wrapped =
            console
                .style
                .wrap_after(&format!("  {when:<time_width$}  "), 4 + time_width, &text);
        lines.extend(wrapped.into_iter().map(|line| match failed {
            true => console.style.paint(Tone::Failure, &line),
            false => line,
        }));
    }
    lines
}

/// When, in which phase, what happened, and whether it is a failure.
fn describe(entry: &TimelineEntryView) -> (String, String, String, bool) {
    match entry {
        TimelineEntryView::History {
            at,
            phase,
            event,
            to,
            from,
            note,
            ..
        } => {
            let moved = if from == to {
                String::new()
            } else {
                format!(" → {to}")
            };
            let note = note.as_ref().map(|note| format!(": {note}"));
            (
                at.clone(),
                phase.clone(),
                format!("{event}{moved}{}", note.unwrap_or_default()),
                false,
            )
        }
        TimelineEntryView::Session {
            at,
            phase,
            ended,
            outcome,
            ..
        } => {
            let what = match (ended, outcome) {
                (None, _) => "session running".to_string(),
                (Some(_), Some(outcome)) => format!("session ended, reported {outcome}"),
                (Some(_), None) => "session ended".to_string(),
            };
            (at.clone(), phase.clone(), what, false)
        }
        TimelineEntryView::Gate {
            at, phase, passed, ..
        } => (
            at.clone(),
            phase.clone(),
            format!("gate {}", if *passed { "passed" } else { "failed" }),
            !passed,
        ),
        TimelineEntryView::RunFailed { at, phase, message } => (
            at.clone(),
            phase.clone(),
            format!("run failed: {message}"),
            true,
        ),
    }
}

/// The human commands among the next steps, with the number instead of the
/// slug, and `attach` while an agent runs.
fn next_commands(task: &TaskView) -> Vec<String> {
    let name = task
        .number
        .map_or_else(|| task.slug.clone(), |number| number.to_string());
    let mut commands: Vec<String> = task
        .next_steps
        .iter()
        .filter(|step| !is_agent_step(step))
        .map(|step| step.replacen(&task.slug, &name, 1))
        .collect();
    if task.agent_running {
        commands.push(format!("factory attach {name}"));
    }
    commands
}

fn is_agent_step(step: &str) -> bool {
    let words: Vec<&str> = step.split_whitespace().collect();
    match words.as_slice() {
        [_, verb, ..] if AGENT_VERBS.contains(verb) => true,
        [_, "question", "add", ..] | [_, "finding", "add" | "fixed", ..] => true,
        _ => false,
    }
}

fn full_lines(task: &TaskView, console: &Console) -> Vec<String> {
    let mut lines = vec!["description:".to_string()];
    for line in task.description.lines() {
        let wrapped = console.style.wrap_after("  ", 2, line);
        if line.trim().is_empty() {
            lines.push(String::new());
        }
        lines.extend(wrapped);
    }
    let mut field = |label: &str, value: Option<&String>| {
        if let Some(value) = value {
            lines.push(format!("{label:<14}{value}"));
        }
    };
    field("worktree:", task.worktree.as_ref());
    field("branch:", task.branch.as_ref());
    field("task files:", task.task_dir.as_ref());
    for attachment in task.attachments.iter().flatten() {
        field("attachment:", Some(&attachment.path));
    }
    field("plan:", task.plan.as_ref());
    field("playbook:", task.playbook.as_ref());
    let route = task
        .route
        .as_ref()
        .map(|route| match route.reasons.is_empty() {
            true => route.kind.clone(),
            false => format!("{} ({})", route.kind, route.reasons.join("; ")),
        });
    field("route:", route.as_ref());
    lines.push("all next steps:".to_string());
    lines.extend(task.next_steps.iter().map(|step| format!("  {step}")));
    lines
}

fn cost_lines(timeline: &TimelineView) -> Vec<String> {
    let mut phases: Vec<(String, usize, u64, u64)> = Vec::new();
    for entry in &timeline.entries {
        let TimelineEntryView::Session {
            phase,
            seconds,
            usage,
            ..
        } = entry
        else {
            continue;
        };
        let cost = usage.as_ref().map_or(0, |usage| usage.cost_usd);
        match phases.iter_mut().find(|known| &known.0 == phase) {
            Some(known) => {
                known.1 += 1;
                known.2 += seconds.unwrap_or(0);
                known.3 += cost;
            }
            None => phases.push((phase.clone(), 1, seconds.unwrap_or(0), cost)),
        }
    }
    let rows: Vec<(String, String, String, String)> = phases
        .iter()
        .map(|(phase, sessions, seconds, cost)| {
            (
                phase.clone(),
                format!(
                    "{sessions} session{}",
                    if *sessions == 1 { "" } else { "s" }
                ),
                span(*seconds as i64),
                dollars_text(*cost),
            )
        })
        .collect();
    let width = |pick: fn(&(String, String, String, String)) -> usize| {
        rows.iter().map(pick).max().unwrap_or(0)
    };
    let (phase_width, sessions_width, span_width) = (
        width(|row| row.0.chars().count()).max("total".len()),
        width(|row| row.1.chars().count()),
        width(|row| row.2.chars().count()),
    );
    let mut lines = vec!["cost:".to_string()];
    for (phase, sessions, span, cost) in &rows {
        lines.push(format!(
            "  {phase:<phase_width$}  {sessions:<sessions_width$}  {span:<span_width$}  {cost}"
        ));
    }
    let total: u64 = phases.iter().map(|phase| phase.3).sum();
    lines.push(format!(
        "  {:<phase_width$}  {}",
        "total",
        dollars_text(total)
    ));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, after, client, config_repository, console, finding, finding_repository, playbook,
        playbook_repository, question, question_repository, reported_in, slug, some_config,
        task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::views::timeline_view::SessionUsageView;

    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
    use factory_core::views::phase_clock_view::PhaseClockView;

    #[test]
    fn it_should_show_a_task_with_its_next_steps() {
        let dir = TestFactoryDir::new();
        let task = Task {
            failed_gates: 1,
            pull_request_url: Some("https://example.test/pr/1".to_string()),
            ..task_in(Phase::Building)
        };
        task_repository(&dir, &[task]);
        let rust_build = playbook(&dir, "rust-build", Phase::Building);
        config_repository(&dir, &building_with("rust-build"));
        playbook_repository(&dir, std::slice::from_ref(&rust_build));

        let response = run(&client(&dir), SLUG.to_string());

        assert_eq!(
            response,
            Ok(TaskView {
                cost_usd: Some(0),
                green_gate: None,
                queued_for_slot: false,
                slug: "add-due-dates".to_string(),
                number: None,
                title: None,
                title_pending: false,
                auto_build: false,
                description: "Add due dates".to_string(),
                phase: "building".to_string(),
                blocked: None,
                failed_gates: 1,
                round_cap: Some(2),
                reported: None,
                pull_request_url: Some("https://example.test/pr/1".to_string()),
                worktree: None,
                branch: Some("add-due-dates".to_string()),
                kept_branch: None,
                task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                attachment_names: vec![],
                playbook: Some(rust_build.path.display().to_string()),
                playbook_problem: None,
                plan: None,
                waits_on: "agent".to_string(),
                agent_running: false,
                agent_started_at: None,
                phase_clock: Some(PhaseClockView {
                    seconds: 0,
                    since: Some("2026-01-01T00:00:00+00:00".to_string()),
                }),
                plan_gap: None,
                open_questions: 0,
                findings_awaiting_decision: 0,
                plan_progress: None,
                archived: false,
                note: None,
                comment: None,
                failed_checks: None,
                problem: None,
                next_steps: vec![
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates plan-gap --reason \"<why>\"".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                updated_at: "2026-01-01T00:00:00+00:00".to_string(),
                route: None,
                complexity: None,
                revise_rounds: 0,
                review_round_cap: None,
                revise_reasons: vec![],
                waiting_for: None,
                comments_waiting: 0,
                follow_up_of: None,
                pull_request_status: None,
                changes: None,
                current_log: None,
            })
        );
    }

    #[test]
    fn it_should_say_whether_an_agent_is_running_the_task() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(&dir, &[task_in(Phase::Building)]);
        let locks = TaskLocks::new(dir.paths());
        let running = || run(&client(&dir), SLUG.to_string()).unwrap().agent_running;

        let idle = running();
        let held = locks.try_acquire_run(&slug()).unwrap();
        let busy = running();
        drop(held);
        let idle_again = running();

        assert_eq!((idle, busy, idle_again), (false, true, false));
    }

    #[test]
    fn it_should_show_the_next_steps_of_every_situation() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let situations = [
            task_in(Phase::Backlog),
            task_in(Phase::Planning),
            task_in(Phase::ReadyToBuild),
            reported_in(Phase::Building, Outcome::Done, None),
            Task {
                blocked: Some("which format?".to_string()),
                ..task_in(Phase::Verification)
            },
            task_in(Phase::Review),
            task_in(Phase::Closed),
            task_in(Phase::Cancelled),
        ];

        let next_steps: Vec<Vec<String>> = situations
            .into_iter()
            .map(|task| {
                task_repository(&dir, &[task]);
                run(&client(&dir), SLUG.to_string()).unwrap().next_steps
            })
            .collect();

        assert_eq!(
            next_steps,
            vec![
                vec!["factory plan add-due-dates".to_string()],
                vec![
                    "factory report add-due-dates done".to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                vec![
                    "factory build add-due-dates".to_string(),
                    "factory feedback add-due-dates \"<text>\"".to_string()
                ],
                vec!["factory advance add-due-dates".to_string(),],
                vec!["factory answer add-due-dates".to_string()],
                vec!["factory route add-due-dates human".to_string()],
                vec![],
                vec![],
            ]
        );
    }

    #[test]
    fn it_should_ask_for_the_complexity_when_publishing_or_revising() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        let next_steps: Vec<Vec<String>> = [Phase::Publishing, Phase::Revise]
            .into_iter()
            .map(|phase| {
                task_repository(&dir, &[task_in(phase)]);
                run(&client(&dir), SLUG.to_string()).unwrap().next_steps
            })
            .collect();

        let done = "factory report add-due-dates done --complexity <low|medium|high> \
                    --complexity-reason \"<why>\"";
        assert_eq!(
            next_steps,
            vec![
                vec![
                    done.to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
                vec![
                    "factory comment add-due-dates <comment-id> \
                     <done|question|follow-up|finding> --note \"<one line>\""
                        .to_string(),
                    done.to_string(),
                    "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
                ],
            ]
        );
    }

    #[test]
    fn it_should_say_who_makes_the_next_move_in_every_situation() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let situations = [
            task_in(Phase::Backlog),
            task_in(Phase::Planning),
            task_in(Phase::ReadyToBuild),
            Task {
                blocked: Some("which format?".to_string()),
                ..task_in(Phase::Verification)
            },
            task_in(Phase::Review),
            task_in(Phase::Closed),
            task_in(Phase::Cancelled),
        ];

        let waits_on: Vec<String> = situations
            .into_iter()
            .map(|task| {
                task_repository(&dir, &[task]);
                run(&client(&dir), SLUG.to_string()).unwrap().waits_on
            })
            .collect();

        assert_eq!(
            waits_on,
            [
                "human",
                "agent",
                "human",
                "human",
                "pull-request",
                "nobody",
                "nobody"
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_show_the_checks_that_failed_last_only_while_in_their_phase() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let failed_twice = Task {
            failed_gates: 2,
            ..after(
                after(
                    after(
                        task_in(Phase::Building),
                        "gate failed",
                        Phase::Building,
                        Phase::Building,
                        Some("test"),
                    ),
                    "gate failed",
                    Phase::Building,
                    Phase::Building,
                    Some("lint"),
                ),
                "agent started",
                Phase::Building,
                Phase::Building,
                None,
            )
        };
        let moved_on = Task {
            phase: Phase::Verification,
            failed_gates: 0,
            ..failed_twice.clone()
        };

        let failed_checks: Vec<Option<String>> = [failed_twice, moved_on]
            .into_iter()
            .map(|task| {
                task_repository(&dir, &[task]);
                run(&client(&dir), SLUG.to_string()).unwrap().failed_checks
            })
            .collect();

        assert_eq!(failed_checks, vec![Some("lint".to_string()), None]);
    }

    #[test]
    fn it_should_show_the_checks_of_a_failed_gate_after_a_stall_in_the_same_phase() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let failed = after(
            task_in(Phase::Building),
            "gate failed",
            Phase::Building,
            Phase::Building,
            Some("lint"),
        );
        task_repository(&dir, &[stalled(failed, Phase::Building, 2)]);

        let response = run(&client(&dir), SLUG.to_string()).map(|view| view.failed_checks);

        assert_eq!(response, Ok(Some("lint".to_string())));
    }

    #[test]
    fn it_should_not_show_the_checks_of_an_earlier_phase_after_a_stall() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let failed = after(
            task_in(Phase::Building),
            "gate failed",
            Phase::Building,
            Phase::Building,
            Some("lint"),
        );
        let moved = Task {
            phase: Phase::Verification,
            ..after(failed, "done", Phase::Building, Phase::Verification, None)
        };
        task_repository(&dir, &[stalled(moved, Phase::Verification, 1)]);

        let response = run(&client(&dir), SLUG.to_string()).map(|view| view.failed_checks);

        assert_eq!(response, Ok(None));
    }

    #[test]
    fn it_should_not_show_the_checks_from_before_an_answer_after_a_stall() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let failed = after(
            task_in(Phase::Building),
            "gate failed",
            Phase::Building,
            Phase::Building,
            Some("test"),
        );
        let answered = after(
            failed,
            "answered",
            Phase::Building,
            Phase::Building,
            Some("the test database is back"),
        );
        task_repository(&dir, &[stalled(answered, Phase::Building, 1)]);

        let response = run(&client(&dir), SLUG.to_string()).map(|view| view.failed_checks);

        assert_eq!(response, Ok(None));
    }

    #[test]
    fn it_should_show_a_playbook_only_where_an_agent_works() {
        let dir = TestFactoryDir::new();
        let declared = FactoryConfig {
            planning: PhaseConfig::with_playbook("openspec-plan"),
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            publishing: PhaseConfig::with_playbook("pr-with-evidence"),
            revise: PhaseConfig::with_playbook("pr-revise"),
            ..some_config()
        };
        config_repository(&dir, &declared);
        playbook_repository(
            &dir,
            &[
                playbook(&dir, "openspec-plan", Phase::Planning),
                playbook(&dir, "rust-build", Phase::Building),
                playbook(&dir, "rust-audit", Phase::Verification),
                playbook(&dir, "pr-with-evidence", Phase::Publishing),
                playbook(&dir, "pr-revise", Phase::Revise),
            ],
        );

        let shown: Vec<(Option<String>, Option<String>)> = Phase::ALL
            .into_iter()
            .map(|phase| {
                task_repository(&dir, &[task_in(phase)]);
                let view = run(&client(&dir), SLUG.to_string()).unwrap();
                (view.playbook, view.playbook_problem)
            })
            .collect();

        let path = |name: &str| {
            let file = dir.playbooks_dir().join(format!("{name}.md"));
            (Some(file.display().to_string()), None)
        };
        assert_eq!(
            shown,
            vec![
                (None, None),
                path("openspec-plan"),
                (None, None),
                path("rust-build"),
                path("rust-audit"),
                path("pr-with-evidence"),
                (None, None),
                path("pr-revise"),
                (None, None),
                (None, None),
                (None, None),
            ]
        );
    }

    #[test]
    fn it_should_show_a_set_playbook_by_its_path() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &building_with("typescript/build"));
        playbook_repository(&dir, &[playbook(&dir, "typescript/build", Phase::Building)]);
        task_repository(&dir, &[task_in(Phase::Building)]);

        let view = run(&client(&dir), SLUG.to_string()).unwrap();

        let path = dir.playbooks_dir().join("typescript").join("build.md");
        assert_eq!(
            (view.playbook, view.playbook_problem),
            (Some(path.display().to_string()), None)
        );
    }

    #[test]
    fn it_should_show_why_a_phase_has_no_usable_playbook() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Building)]);
        playbook_repository(
            &dir,
            &[
                playbook(&dir, "rust-audit", Phase::Verification),
                playbook(&dir, "broken", Phase::Building),
            ],
        );
        let broken = dir.playbooks_dir().join("broken.md");
        std::fs::write(&broken, "# no frontmatter\n").unwrap();
        let configs = [
            some_config(),
            building_with("rust-build"),
            building_with("rust-audit"),
            building_with("../rust-build"),
            building_with("broken"),
        ];

        let problems: Vec<(Option<String>, Option<String>)> = configs
            .into_iter()
            .map(|config| {
                config_repository(&dir, &config);
                let view = run(&client(&dir), SLUG.to_string()).unwrap();
                (view.playbook, view.playbook_problem)
            })
            .collect();

        assert_eq!(
            problems,
            vec![
                (
                    None,
                    Some(
                        "no playbook declared for building; set `playbook` under [building] in \
                         the config"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook 'rust-build' not found; create rust-build.md in the playbooks \
                         directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook 'rust-audit' is written for verification, but it is declared \
                         for building"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(
                        "playbook name must be <name> or <set>/<name>, each part kebab-case, \
                         starting with a letter and at most 50 characters: '../rust-build'"
                            .to_string()
                    )
                ),
                (
                    None,
                    Some(format!(
                        "could not read the playbook at {}: it does not start with a frontmatter",
                        broken.display()
                    ))
                ),
            ]
        );
    }

    #[test]
    fn it_should_show_that_the_factory_is_not_initialised() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Building)]);

        let view = run(&client(&dir), SLUG.to_string()).unwrap();

        assert_eq!(
            (view.playbook, view.playbook_problem),
            (
                None,
                Some(
                    "the factory is not initialised in this repository; run `factory init`"
                        .to_string()
                )
            )
        );
    }

    #[test]
    fn it_should_fail_to_show_a_missing_task() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        assert_eq!(
            run(&client(&dir), SLUG.to_string()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_show_if_slug_is_invalid() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());

        assert_eq!(
            run(&client(&dir), "../etc".to_string()),
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "task slug must be kebab-case, start with a letter and be at most 50 \
                 characters: '../etc'"
            ))
        );
    }

    #[test]
    fn it_should_say_to_decide_if_findings_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let waiting = Task {
            blocked: Some("2 findings need a decision".to_string()),
            ..task_in(Phase::Verification)
        };
        task_repository(&dir, &[waiting]);
        finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );

        let view = run(&client(&dir), SLUG.to_string()).unwrap();

        assert_eq!(
            (view.next_steps, view.findings_awaiting_decision),
            (
                vec![
                    "factory answer add-due-dates F2=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>"
                        .to_string()
                ],
                2
            )
        );
    }

    #[test]
    fn it_should_show_where_the_plan_is_if_the_project_says_where_plans_go() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            ..some_config()
        };
        config_repository(&dir, &config);
        let in_worktree = Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..task_in(Phase::ReadyToBuild)
        };
        let tasks = [in_worktree, task_in(Phase::Backlog)];

        let plans: Vec<Option<String>> = tasks
            .into_iter()
            .map(|task| {
                task_repository(&dir, &[task]);
                run(&client(&dir), SLUG.to_string()).unwrap().plan
            })
            .collect();

        assert_eq!(
            plans,
            vec![
                Some("/worktrees/add-due-dates/openspec/changes/add-due-dates".to_string()),
                None
            ]
        );
    }

    #[test]
    fn it_should_say_a_planning_task_builds_by_itself() {
        let task = TaskView::from(task_in(Phase::Planning).with_auto_build(true));

        let shown = text(&report_of(task, vec![]), SHORT, &console());

        assert_eq!(
            shown.lines().nth(2),
            Some("auto build: builds once the plan is ready, without approval")
        );
    }

    #[test]
    fn it_should_not_say_auto_build_once_building() {
        let task = TaskView::from(task_in(Phase::Building).with_auto_build(true));

        let shown = text(&report_of(task, vec![]), SHORT, &console());

        assert!(!shown.contains("auto build:"), "{shown}");
    }

    #[test]
    fn it_should_say_a_task_waits_for_a_heavy_work_slot() {
        let task = TaskView {
            queued_for_slot: true,
            ..TaskView::from(task_in(Phase::Building))
        };

        let shown = text(&report_of(task, vec![]), SHORT, &console());

        assert!(shown.contains("waiting for a heavy-work slot"), "{shown}");
    }

    #[test]
    fn it_should_show_a_blocked_task_in_short() {
        let report = StatusReport {
            questions: vec![QuestionView {
                id: "Q1".to_string(),
                phase: "planning".to_string(),
                question: "Add terminal_size?".to_string(),
                context: None,
                options: vec![],
                recommendation: "a".to_string(),
                status: "open".to_string(),
                answer: None,
            }],
            ..report_of(
                TaskView {
                    pull_request_url: Some("https://example.test/pr/1".to_string()),
                    ..blocked_task()
                },
                vec![
                    TimelineEntryView::Gate {
                        at: "2025-12-31T21:00:00+00:00".to_string(),
                        phase: "building".to_string(),
                        passed: false,
                        checks: vec![],
                    },
                    TimelineEntryView::Session {
                        at: "2025-12-31T23:40:00+00:00".to_string(),
                        phase: "planning".to_string(),
                        log: "x.jsonl".to_string(),
                        ended: Some("done".to_string()),
                        seconds: Some(60),
                        outcome: Some("needs-human".to_string()),
                        usage: None,
                    },
                ],
            )
        };

        assert_eq!(
            text(&report, SHORT, &console()),
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             blocked: 1 question(s)\n\
             PR: https://example.test/pr/1\n\
             \n\
             Make the CLI usable from a phone\n\
             second line\n\
             third line\n\
             open:\n\
             \x20 Q1  Add terminal_size?\n\
             activity:\n\
             \x20 yesterday  building: gate failed\n\
             \x20 20m ago    planning: session ended, reported needs-human\n\
             next:\n\
             \x20 factory answer 29 Q1=<answer>\n"
        );
    }

    #[test]
    fn it_should_wrap_long_open_items_under_their_text() {
        let task = TaskView {
            next_steps: vec![],
            ..blocked_task()
        };
        let report = StatusReport {
            questions: vec![QuestionView {
                id: "Q1".to_string(),
                phase: "planning".to_string(),
                question: "Should the CLI read the width of the terminal it prints to?".to_string(),
                context: None,
                options: vec![],
                recommendation: "a".to_string(),
                status: "open".to_string(),
                answer: None,
            }],
            ..report_of(task, vec![])
        };

        assert_eq!(
            text(&report, SHORT, &console()),
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             blocked: 1 question(s)\n\
             \n\
             Make the CLI usable from a phone\n\
             second line\n\
             third line\n\
             open:\n\
             \x20 Q1  Should the CLI read the width of the terminal it\n\
             \x20     prints to?\n"
        );
    }

    #[test]
    fn it_should_wrap_long_activity_entries_under_their_text() {
        let task = TaskView {
            blocked: None,
            next_steps: vec![],
            description: String::new(),
            ..blocked_task()
        };
        let entries = vec![TimelineEntryView::History {
            at: "2025-12-31T23:42:00+00:00".to_string(),
            phase: "planning".to_string(),
            event: "agent stalled".to_string(),
            from: "planning".to_string(),
            to: "planning".to_string(),
            note: Some("the agent ended without reporting an outcome".to_string()),
            details: None,
        }];

        assert_eq!(
            text(&report_of(task, entries), SHORT, &console()),
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             \n\
             activity:\n\
             \x20 18m ago  planning: agent stalled: the agent ended without\n\
             \x20          reporting an outcome\n"
        );
    }

    #[test]
    fn it_should_show_only_the_first_lines_of_the_description() {
        let task = TaskView {
            description: (1..=10).map(|n| format!("line {n}\n")).collect(),
            blocked: None,
            next_steps: vec![],
            ..blocked_task()
        };

        let shown = text(&report_of(task, vec![]), SHORT, &console());

        assert_eq!(
            shown,
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             \n\
             line 1\n\
             line 2\n\
             line 3\n\
             …\n"
        );
    }

    #[test]
    fn it_should_show_the_last_five_activity_entries() {
        let entries: Vec<_> = (1..=7)
            .map(|n| {
                entry(
                    &format!("2025-12-31T2{}:00:00+00:00", n % 4),
                    "planning",
                    &format!("event {n}"),
                )
            })
            .collect();
        let task = TaskView {
            next_steps: vec![],
            ..blocked_task()
        };

        let shown = text(&report_of(task, entries), SHORT, &console());

        assert_eq!(
            shown,
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             blocked: 1 question(s)\n\
             \n\
             Make the CLI usable from a phone\n\
             second line\n\
             third line\n\
             activity:\n\
             \x20 yesterday  planning: event 3\n\
             \x20 yesterday  planning: event 4\n\
             \x20 yesterday  planning: event 5\n\
             \x20 yesterday  planning: event 6\n\
             \x20 yesterday  planning: event 7\n"
        );
    }

    #[test]
    fn it_should_list_only_human_next_steps_by_number() {
        let task = TaskView {
            blocked: None,
            waits_on: "human".to_string(),
            phase: "ready-to-build".to_string(),
            next_steps: vec![
                "factory build add-due-dates".to_string(),
                "factory feedback add-due-dates \"<text>\"".to_string(),
                "factory report add-due-dates done".to_string(),
                "factory question add add-due-dates --question x".to_string(),
            ],
            ..blocked_task()
        };

        assert_eq!(
            next_commands(&task),
            vec![
                "factory build 29".to_string(),
                "factory feedback 29 \"<text>\"".to_string()
            ]
        );
    }

    #[test]
    fn it_should_offer_attach_while_an_agent_runs() {
        let task = TaskView {
            blocked: None,
            agent_running: true,
            waits_on: "agent".to_string(),
            next_steps: vec!["factory report add-due-dates done".to_string()],
            ..blocked_task()
        };

        assert_eq!(next_commands(&task), vec!["factory attach 29".to_string()]);
    }

    #[test]
    fn it_should_wrap_a_long_blocked_reason() {
        let reason =
            "round cap reached in building; gate failed: tests, lint and the e2e suite all fail";
        let task = TaskView {
            blocked: Some(reason.to_string()),
            next_steps: vec![],
            ..blocked_task()
        };

        let shown = text(&report_of(task, vec![]), SHORT, &console());

        assert_eq!(
            shown.lines().skip(2).take(2).collect::<Vec<_>>(),
            vec![
                "blocked: round cap reached in building; gate failed: tests,",
                "         lint and the e2e suite all fail"
            ]
        );
    }

    #[test]
    fn it_should_show_paths_and_every_next_step_with_full() {
        let task = TaskView {
            worktree: Some("/wt/add-due-dates".to_string()),
            branch: Some("add-due-dates".to_string()),
            next_steps: vec!["factory report add-due-dates done".to_string()],
            ..blocked_task()
        };
        let full = StatusDetail {
            full: true,
            cost: false,
        };

        let shown = text(&report_of(task, vec![]), full, &console());

        assert!(
            shown.contains(
                "description:\n  Make the CLI usable from a phone\n  second line\n  third line\n"
            ),
            "{shown}"
        );
        assert!(
            shown.contains("worktree:     /wt/add-due-dates\nbranch:       add-due-dates\n"),
            "{shown}"
        );
        assert!(
            shown.ends_with("all next steps:\n  factory report add-due-dates done\n"),
            "{shown}"
        );
    }

    #[test]
    fn it_should_print_the_whole_description_once_with_full() {
        let full = StatusDetail {
            full: true,
            cost: false,
        };

        let shown = text(&report_of(blocked_task(), vec![]), full, &console());

        assert_eq!(
            (
                shown.matches("second line").count(),
                shown.contains("…"),
                shown.find("next:") < shown.find("description:")
            ),
            (1, false, true)
        );
    }

    #[test]
    fn it_should_show_cost_per_phase() {
        let session = |phase: &str, seconds: u64, micros: u64| TimelineEntryView::Session {
            at: "2025-12-31T23:00:00+00:00".to_string(),
            phase: phase.to_string(),
            log: "x.jsonl".to_string(),
            ended: Some("done".to_string()),
            seconds: Some(seconds),
            outcome: None,
            usage: Some(SessionUsageView {
                cost_usd: micros,
                output_tokens: 1,
                cache_write_tokens: 1,
            }),
        };
        let entries = vec![
            session("planning", 480, 1_000_000),
            session("planning", 360, 1_260_000),
            session("building", 3600, 5_000_000),
        ];
        let cost = StatusDetail {
            full: false,
            cost: true,
        };

        let shown = text(&report_of(blocked_task(), entries), cost, &console());

        assert_eq!(
            shown,
            "#29 Phone CLI\n\
             planning · needs you · 18m\n\
             blocked: 1 question(s)\n\
             \n\
             Make the CLI usable from a phone\n\
             second line\n\
             third line\n\
             activity:\n\
             \x20 yesterday  planning: session ended\n\
             \x20 yesterday  planning: session ended\n\
             \x20 yesterday  building: session ended\n\
             next:\n\
             \x20 factory answer 29 Q1=<answer>\n\
             cost:\n\
             \x20 planning  2 sessions  14m  $2.26\n\
             \x20 building  1 session   1h   $5.00\n\
             \x20 total     $7.26\n"
        );
    }

    #[test]
    fn it_should_report_only_the_findings_that_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(
            &dir,
            &[Task {
                blocked: Some("a finding waits".to_string()),
                ..task_in(Phase::Verification)
            }],
        );
        finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
            ],
        );

        let report = report(&client(&dir), SLUG.to_string()).unwrap();

        assert_eq!(
            report.findings,
            vec![FindingView::from(finding(
                "F2",
                FindingStatus::NeedsDecision
            ))]
        );
    }

    #[test]
    fn it_should_report_the_questions_that_wait() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(
            &dir,
            &[Task {
                blocked: Some("1 question(s)".to_string()),
                ..task_in(Phase::Planning)
            }],
        );
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);

        let report = report(&client(&dir), SLUG.to_string()).unwrap();

        assert_eq!(
            report.questions,
            vec![QuestionView::from(question("Q1", QuestionStatus::Open))]
        );
    }

    fn building_with(playbook: &str) -> FactoryConfig {
        FactoryConfig {
            building: PhaseConfig::with_playbook(playbook),
            ..some_config()
        }
    }

    /// The task after an agent started in its phase and ended without
    /// reporting, with the rounds it has failed so far.
    fn stalled(task: Task, phase: Phase, failed_gates: u32) -> Task {
        let started = after(task, "agent started", phase, phase, None);
        Task {
            failed_gates,
            ..after(
                started,
                "agent stalled",
                phase,
                phase,
                Some("the agent ended without reporting an outcome"),
            )
        }
    }

    fn blocked_task() -> TaskView {
        TaskView {
            number: Some(29),
            title: Some("Phone CLI".to_string()),
            blocked: Some("1 question(s)".to_string()),
            waits_on: "human".to_string(),
            phase: "planning".to_string(),
            phase_clock: None,
            updated_at: "2025-12-31T23:42:00+00:00".to_string(),
            description: "Make the CLI usable from a phone\nsecond line\nthird line".to_string(),
            next_steps: vec!["factory answer add-due-dates Q1=<answer>".to_string()],
            ..TaskView::from(task_in(Phase::Planning))
        }
    }

    fn entry(at: &str, phase: &str, event: &str) -> TimelineEntryView {
        TimelineEntryView::History {
            at: at.to_string(),
            phase: phase.to_string(),
            event: event.to_string(),
            from: phase.to_string(),
            to: phase.to_string(),
            note: None,
            details: None,
        }
    }

    fn report_of(task: TaskView, entries: Vec<TimelineEntryView>) -> StatusReport {
        StatusReport {
            task,
            questions: vec![],
            findings: vec![],
            timeline: TimelineView {
                slug: "add-due-dates".to_string(),
                entries,
            },
        }
    }

    const SHORT: StatusDetail = StatusDetail {
        full: false,
        cost: false,
    };
}
