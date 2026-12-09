use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::style::Style;
use super::waiting_label::waiting_label;
use factory_core::api::query::Query;
use factory_core::infrastructure::shared::clock::Clock;
use factory_core::views::archive_view::ArchiveView;
use factory_core::views::task_view::{TaskListView, TaskView};

/// The project's open tasks, and with `ended` those that ended in the last
/// 3 days too.
pub fn run(client: &Client, waiting: bool, ended: bool) -> Result<TaskListView, CliError> {
    let list: TaskListView = client.query(Query::List { waiting })?;
    Ok(if ended {
        list
    } else {
        TaskListView {
            tasks: list.tasks.into_iter().filter(is_open).collect(),
            ..list
        }
    })
}

/// The text of a list: one short row per task.
pub fn rows(list: &TaskListView, console: &Console) -> String {
    if list.tasks.is_empty() && list.waiting_only {
        return "no task is waiting on you\n".to_string();
    }
    if list.tasks.is_empty() {
        return "no tasks; add one with `factory add \"<description>\"`\n".to_string();
    }
    row_lines(&list.tasks, &console.style, console.clock.as_ref())
        .into_iter()
        .map(|row| row + "\n")
        .collect()
}

/// One row per task: `#29  planning  needs you · 18m  Phone CLI`.
pub fn row_lines(tasks: &[TaskView], style: &Style, clock: &dyn Clock) -> Vec<String> {
    let name = |task: &TaskView| task.number.map_or(task.slug.clone(), |n| format!("#{n}"));
    let labels: Vec<_> = tasks
        .iter()
        .map(|task| waiting_label(task, clock))
        .collect();
    let width_of = |texts: Vec<usize>| texts.into_iter().max().unwrap_or(0);
    let names = width_of(
        tasks
            .iter()
            .map(|task| name(task).chars().count())
            .collect(),
    );
    let phases = width_of(
        tasks
            .iter()
            .map(|task| task.phase.chars().count())
            .collect(),
    );
    let waits = width_of(
        labels
            .iter()
            .map(|(label, _)| label.chars().count())
            .collect(),
    );
    tasks
        .iter()
        .zip(labels)
        .map(|(task, (label, tone))| {
            let used = names + phases + waits + 6;
            let title = task.title.as_deref().unwrap_or(&task.slug);
            let padding = " ".repeat(waits - label.chars().count());
            let label = match tone {
                Some(tone) => style.paint(tone, &label),
                None => label,
            };
            format!(
                "{:<names$}  {:<phases$}  {label}{padding}  {}",
                name(task),
                task.phase,
                style.cut(used, title),
            )
        })
        .collect()
}

/// A task that is neither closed nor cancelled.
pub fn is_open(task: &TaskView) -> bool {
    !matches!(task.phase.as_str(), "closed" | "cancelled")
}

/// The project's archived tasks, a page at a time.
pub fn run_archived(
    client: &Client,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<ArchiveView, CliError> {
    client.query(Query::Archive {
        search: None,
        outcome: None,
        sort,
        offset,
        limit,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use chrono::Duration;

    use super::*;
    use crate::cli::test_support::{
        client, client_outside, console, ended, finding, finding_repository, idle,
        initialise_project, now, numbered, question, question_repository, slug, some_task, task_in,
        task_repository, titled, without_playbooks,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::phase_usage::PhaseUsage;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::domain::task::task_summary::TaskSummary;
    use factory_core::domain::task::task_title::TaskTitle;
    use factory_core::domain::task::task_usage::TaskUsage;
    use factory_core::views::project_board_view::ProjectBoardView;

    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};
    use factory_core::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
    use factory_core::views::task_view::TaskView;

    #[test]
    fn it_should_list_the_archived_tasks_as_text() {
        let dir = TestFactoryDir::new();
        let merged = Task {
            usage: Some(TaskUsage {
                building: PhaseUsage {
                    cost_micros: 31_200_000,
                    seconds: 11_400,
                },
                ..TaskUsage::default()
            }),
            title: Some(TaskTitle::new("Pin todos").unwrap()),
            pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
            ..ended("pin-todos", Phase::Closed, "merged", 31)
        };
        task_repository(
            &dir,
            &[
                ended("remote-sync", Phase::Cancelled, "cancelled", 34),
                merged,
            ],
        );

        let response = run_archived(&client(&dir), None, None, None);

        assert_eq!(
            response.unwrap().to_string(),
            "2025-12-01  merged    PR #41   3 h 10 m  $31.20   pin-todos  Pin todos\n\
             2025-11-28  cancelled -        -         $0.00    remote-sync\n"
        );
    }

    #[test]
    fn it_should_say_how_to_read_more_archived_tasks() {
        let dir = TestFactoryDir::new();
        task_repository(
            &dir,
            &[
                ended("one", Phase::Closed, "closed", 8),
                ended("two", Phase::Closed, "closed", 9),
                ended("three", Phase::Closed, "closed", 10),
            ],
        );

        let response = run_archived(&client(&dir), None, None, Some(2));

        assert_eq!(
            response.unwrap().to_string(),
            "2025-12-24  merged    -        -         $0.00    one\n\
             2025-12-23  merged    -        -         $0.00    two\n\
             more: factory list --archived --offset 2\n"
        );
    }

    #[test]
    fn it_should_list_the_archived_tasks_by_cost() {
        let dir = TestFactoryDir::new();
        let costing = |slug: &str, dollars: u64, days: i64| Task {
            usage: Some(TaskUsage {
                building: PhaseUsage {
                    cost_micros: dollars * 1_000_000,
                    seconds: 60,
                },
                ..TaskUsage::default()
            }),
            ..ended(slug, Phase::Closed, "closed", days)
        };
        task_repository(
            &dir,
            &[
                costing("cheap", 5, 8),
                costing("dear", 40, 9),
                costing("middle", 12, 10),
            ],
        );

        let response = run_archived(&client(&dir), Some("cost".to_string()), None, Some(2));

        assert_eq!(
            response.unwrap().to_string(),
            "2025-12-23  merged    -        1 m       $40.00   dear\n\
             2025-12-22  merged    -        1 m       $12.00   middle\n\
             more: factory list --archived --sort cost --offset 2\n"
        );
    }

    #[test]
    fn it_should_say_there_are_no_archived_tasks() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[some_task()]);

        let response = run_archived(&client(&dir), None, None, None);

        assert_eq!(response.unwrap().to_string(), "no archived tasks\n");
    }

    #[test]
    fn it_should_list_all_tasks() {
        let dir = TestFactoryDir::new();
        let older = some_task();
        let newer = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            created_at: now() + Duration::seconds(1),
            blocked: Some("which format?".to_string()),
            ..task_in(Phase::Building)
        };
        task_repository(&dir, &[newer.clone(), older.clone()]);

        let response = run(&client(&dir), false, false);

        assert_eq!(
            response,
            Ok(TaskListView::all(vec![idle(older), idle(newer)]))
        );
    }

    #[test]
    fn it_should_list_only_the_tasks_waiting_on_a_human() {
        let dir = TestFactoryDir::new();
        let named = |slug: &str, task: Task| Task {
            slug: TaskSlug::new(slug).unwrap(),
            ..task
        };
        let backlog = named("a-backlog", some_task());
        let planning = named("b-planning", task_in(Phase::Planning));
        let ready = named("c-ready", task_in(Phase::ReadyToBuild));
        let stuck = named(
            "d-stuck",
            Task {
                blocked: Some("which format?".to_string()),
                ..task_in(Phase::Building)
            },
        );
        let published = named("e-published", task_in(Phase::Review));
        let done = named("f-done", task_in(Phase::Closed));
        task_repository(
            &dir,
            &[
                backlog.clone(),
                planning,
                ready.clone(),
                stuck.clone(),
                published,
                done,
            ],
        );

        let response = run(&client(&dir), true, false);

        assert_eq!(
            response,
            Ok(TaskListView::waiting(vec![
                idle(backlog),
                idle(ready),
                idle(stuck)
            ]))
        );
    }

    #[test]
    fn it_should_list_nothing_if_there_are_no_tasks() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir), false, false),
            Ok(TaskListView::all(vec![]))
        );
    }

    #[test]
    fn it_should_say_nothing_is_waiting_if_no_task_waits_on_a_human() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Closed)]);

        let response = run(&client(&dir), true, false);

        assert_eq!(response, Ok(TaskListView::waiting(vec![])));
        assert_eq!(response.unwrap().to_string(), "no task is waiting on you\n");
    }

    #[test]
    fn it_should_say_an_agent_is_running_while_it_holds_the_run_lock() {
        let dir = TestFactoryDir::new();
        let task = task_in(Phase::Building);
        task_repository(&dir, std::slice::from_ref(&task));
        let locks = TaskLocks::new(dir.paths());

        let held = locks.try_acquire_run(&slug()).unwrap();
        let busy = run(&client(&dir), false, false);
        drop(held);
        let idle_again = run(&client(&dir), false, false);

        let running = TaskSummary {
            agent_running: true,
            agent_started_at: None,
            ..idle(task.clone())
        };
        assert_eq!(
            (busy.clone(), idle_again),
            (
                Ok(TaskListView::all(vec![running])),
                Ok(TaskListView::all(vec![idle(task)]))
            )
        );
        assert_eq!(
            busy.unwrap().to_string(),
            format!("{:<32} {:<22} agent running\n", "add-due-dates", "building")
        );
    }

    #[test]
    fn it_should_count_what_waits_for_a_human() {
        let dir = TestFactoryDir::new();
        let task = Task {
            blocked: Some("findings wait".to_string()),
            ..task_in(Phase::Verification)
        };
        question_repository(
            &dir,
            &[
                question("Q1", QuestionStatus::Open),
                question("Q2", QuestionStatus::Answered),
                question("Q3", QuestionStatus::Open),
            ],
        );
        finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::NeedsDecision),
                finding("F2", FindingStatus::Fixed),
            ],
        );
        task_repository(&dir, std::slice::from_ref(&task));

        let response = run(&client(&dir), false, false);

        assert_eq!(
            response,
            Ok(TaskListView::all(vec![TaskSummary {
                open_questions: 2,
                findings_awaiting_decision: 1,
                ..idle(task)
            }]))
        );
    }

    fn view(slug: &str, number: u32, phase: Phase, title: &str) -> TaskView {
        TaskView::from(titled(slug, number, phase, title))
    }

    #[test]
    fn it_should_list_open_tasks_as_short_rows() {
        let blocked = TaskView {
            blocked: Some("1 question(s)".to_string()),
            waits_on: "human".to_string(),
            phase_clock: None,
            updated_at: "2025-12-31T23:42:00+00:00".to_string(),
            ..view("add-due-dates", 29, Phase::Planning, "Phone CLI")
        };
        let running = TaskView {
            agent_running: true,
            agent_started_at: Some("2025-12-31T23:56:00+00:00".to_string()),
            ..view("json-output", 30, Phase::Building, "Due dates")
        };
        let list = TaskListView {
            tasks: vec![blocked, running],
            waiting_only: false,
        };

        assert_eq!(
            rows(&list, &console()),
            "#29  planning  needs you · 18m  Phone CLI\n\
             #30  building  agent · 4m       Due dates\n"
        );
    }

    #[test]
    fn it_should_leave_ended_tasks_out_unless_asked() {
        let dir = TestFactoryDir::new();
        task_repository(
            &dir,
            &[
                titled("open-one", 29, Phase::Planning, "Open"),
                numbered(ended("old-work", Phase::Closed, "closed", 1), 27),
            ],
        );

        let slugs = |ended| -> Vec<String> {
            run(&client(&dir), false, ended)
                .unwrap()
                .tasks
                .into_iter()
                .map(|task| task.slug)
                .collect()
        };

        assert_eq!(
            (slugs(false), slugs(true)),
            (
                vec!["open-one".to_string()],
                vec!["old-work".to_string(), "open-one".to_string()]
            )
        );
    }

    #[test]
    fn it_should_label_who_each_task_waits_on() {
        let ended_task = TaskView {
            waits_on: "nobody".to_string(),
            ..view("old-work", 27, Phase::Closed, "Old work")
        };
        let on_pr = TaskView {
            waits_on: "pull-request".to_string(),
            ..view("on-pr", 28, Phase::Review, "In review")
        };
        let untitled = TaskView {
            title: None,
            number: None,
            ..view("raw-task", 1, Phase::Backlog, "x")
        };
        let list = TaskListView {
            tasks: vec![
                view("queued-one", 5, Phase::Building, "Queued"),
                on_pr,
                ended_task,
                untitled,
            ],
            waiting_only: false,
        };

        assert_eq!(
            rows(&list, &console()),
            "#5        building  queued           Queued\n\
             #28       review    on PR            In review\n\
             #27       closed    -                Old work\n\
             raw-task  backlog   needs you · <1m  raw-task\n"
        );
    }

    #[test]
    fn it_should_cut_a_long_title_to_the_width() {
        let long = "a very long title that does not fit in sixty columns of a phone";
        let list = TaskListView {
            tasks: vec![view("add-due-dates", 29, Phase::Building, long)],
            waiting_only: false,
        };

        let text = rows(&list, &console());

        assert_eq!(
            text,
            "#29  building  queued  a very long title that does not fit…\n"
        );
        assert!(text.trim_end().chars().count() <= 60);
    }
}
