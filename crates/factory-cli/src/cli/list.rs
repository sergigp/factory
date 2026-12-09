use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::archive_view::ArchiveView;
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::task_view::TaskListView;

pub fn run(client: &Client, waiting: bool) -> Result<TaskListView, CliError> {
    client.query(Query::List { waiting })
}

/// Lists the tasks of every project.
pub fn run_all(client: &Client, waiting: bool) -> Result<ProjectBoardListView, CliError> {
    client.query(Query::ListAll { waiting })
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
        client, client_outside, ended, finding, finding_repository, idle, initialise_project, now,
        question, question_repository, slug, some_task, task_in, task_repository,
        without_playbooks,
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
    fn it_should_leave_archived_tasks_out_of_every_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        let backlog = some_task();
        save(
            home.path(),
            "todo-cli",
            &[
                backlog.clone(),
                ended("old-merge", Phase::Closed, "closed", 7),
            ],
        );

        let response = run_all(&client_outside(home.path(), None), false);

        assert_eq!(
            response,
            Ok(ProjectBoardListView {
                projects: vec![board(
                    "todo-cli",
                    "/code/todo-cli",
                    vec![TaskView::from(backlog)],
                    None
                )],
                waiting_only: false,
            })
        );
    }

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

        let response = run(&client(&dir), false);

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

        let response = run(&client(&dir), true);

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

        assert_eq!(run(&client(&dir), false), Ok(TaskListView::all(vec![])));
    }

    #[test]
    fn it_should_say_nothing_is_waiting_if_no_task_waits_on_a_human() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Closed)]);

        let response = run(&client(&dir), true);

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
        let busy = run(&client(&dir), false);
        drop(held);
        let idle_again = run(&client(&dir), false);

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

        let response = run(&client(&dir), false);

        assert_eq!(
            response,
            Ok(TaskListView::all(vec![TaskSummary {
                open_questions: 2,
                findings_awaiting_decision: 1,
                ..idle(task)
            }]))
        );
    }

    #[test]
    fn it_should_list_the_tasks_of_every_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "api", "/code/api");
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        let backlog = some_task();
        let building = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            ..task_in(Phase::Building)
        };
        save(
            home.path(),
            "todo-cli",
            &[backlog.clone(), building.clone()],
        );

        let response = run_all(&client_outside(home.path(), None), false);

        assert_eq!(
            response,
            Ok(ProjectBoardListView {
                projects: vec![
                    board("api", "/code/api", vec![], None),
                    board(
                        "todo-cli",
                        "/code/todo-cli",
                        vec![TaskView::from(backlog), TaskView::from(building)],
                        None
                    ),
                ],
                waiting_only: false,
            })
        );
    }

    #[test]
    fn it_should_list_only_the_waiting_tasks_of_every_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        let backlog = some_task();
        let building = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            ..task_in(Phase::Building)
        };
        save(home.path(), "todo-cli", &[backlog.clone(), building]);

        let response = run_all(&client_outside(home.path(), None), true);

        assert_eq!(
            response,
            Ok(ProjectBoardListView {
                projects: vec![board(
                    "todo-cli",
                    "/code/todo-cli",
                    vec![TaskView::from(backlog)],
                    None
                )],
                waiting_only: true,
            })
        );
    }

    #[test]
    fn it_should_list_the_other_projects_if_one_cannot_be_read() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "api", "/code/api");
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        let tasks_dir = home.path().join("api").join("tasks");
        fs::write(&tasks_dir, "not a folder").unwrap();
        save(home.path(), "todo-cli", &[some_task()]);

        let response = run_all(&client_outside(home.path(), None), false);

        assert_eq!(
            response,
            Ok(ProjectBoardListView {
                projects: vec![
                    board(
                        "api",
                        "/code/api",
                        vec![],
                        Some(&format!(
                            "could not read {}: Not a directory (os error 20)",
                            tasks_dir.display()
                        ))
                    ),
                    board(
                        "todo-cli",
                        "/code/todo-cli",
                        vec![TaskView::from(some_task())],
                        None
                    ),
                ],
                waiting_only: false,
            })
        );
    }

    #[test]
    fn it_should_fail_to_list_every_project_with_a_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");

        let response = run_all(&client_outside(home.path(), Some("todo-cli")), false);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "--all lists every project; it cannot be combined with --project"
            ))
        );
    }

    fn board(
        name: &str,
        repository: &str,
        tasks: Vec<TaskView>,
        error: Option<&str>,
    ) -> ProjectBoardView {
        ProjectBoardView {
            name: name.to_string(),
            repository: repository.to_string(),
            readiness: without_playbooks(),
            tasks,
            error: error.map(String::from),
        }
    }

    fn save(home: &Path, name: &str, tasks: &[Task]) {
        let repository = FileTaskRepository::new(FactoryPaths::at("/code", home.join(name)));
        tasks.iter().for_each(|task| repository.save(task).unwrap());
    }
}
