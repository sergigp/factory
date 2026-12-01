use super::error::CliError;
use factory_core::domain::project::project::Project;
use factory_core::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::errors::TaskError;
use factory_core::domain::task::task_summary::TaskSummary;
use factory_core::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use factory_core::views::task_view::TaskListView;

pub fn run(lister: &TaskLister, waiting: bool) -> Result<TaskListView, CliError> {
    Ok(if waiting {
        TaskListView::waiting(lister.list_waiting_on_human()?)
    } else {
        TaskListView::all(lister.list()?)
    })
}

/// Lists the tasks of every project. A project whose tasks cannot be read
/// is listed with why, and the others still are.
pub fn run_all(
    projects: &ProjectFinder,
    lister_for: impl Fn(&Project) -> TaskLister,
    project: Option<&str>,
    waiting: bool,
) -> Result<ProjectBoardListView, CliError> {
    if project.is_some() {
        return Err(CliError::new(
            "--all lists every project; it cannot be combined with --project",
        ));
    }
    Ok(ProjectBoardListView {
        projects: projects
            .list()?
            .into_iter()
            .map(|project| {
                let tasks = read(&lister_for(&project), waiting);
                ProjectBoardView::new(project, tasks)
            })
            .collect(),
        waiting_only: waiting,
    })
}

fn read(lister: &TaskLister, waiting: bool) -> Result<Vec<TaskSummary>, TaskError> {
    if waiting {
        lister.list_waiting_on_human()
    } else {
        lister.list()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use chrono::Duration;

    use super::*;
    use crate::cli::test_support::{
        finding, finding_repository, initialise_project, now, question, question_repository, slug,
        some_task, task_in, task_lister,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_finding_repository::FileFindingRepository;
    use factory_core::infrastructure::repositories::file_project_repository::FileProjectRepository;
    use factory_core::infrastructure::repositories::file_question_repository::FileQuestionRepository;
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};
    use factory_core::infrastructure::shared::task_lock::TaskLocks;
    use factory_core::views::task_view::TaskView;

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
        let lister = task_lister(&dir, &[newer.clone(), older.clone()]);

        let response = run(&lister, false);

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
        let published = named("e-published", task_in(Phase::Published));
        let done = named("f-done", task_in(Phase::Closed));
        let lister = task_lister(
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

        let response = run(&lister, true);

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
        let lister = task_lister(&dir, &[]);

        assert_eq!(run(&lister, false), Ok(TaskListView::all(vec![])));
    }

    #[test]
    fn it_should_say_nothing_is_waiting_if_no_task_waits_on_a_human() {
        let dir = TestFactoryDir::new();
        let lister = task_lister(&dir, &[task_in(Phase::Closed)]);

        let response = run(&lister, true);

        assert_eq!(response, Ok(TaskListView::waiting(vec![])));
        assert_eq!(response.unwrap().to_string(), "no task is waiting on you\n");
    }

    #[test]
    fn it_should_say_an_agent_is_running_while_it_holds_the_run_lock() {
        let dir = TestFactoryDir::new();
        let task = task_in(Phase::Building);
        let lister = task_lister(&dir, std::slice::from_ref(&task));
        let locks = TaskLocks::new(dir.paths());

        let held = locks.try_acquire_run(&slug()).unwrap();
        let busy = run(&lister, false);
        drop(held);
        let idle_again = run(&lister, false);

        let running = TaskSummary {
            agent_running: true,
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
        let lister = task_lister(&dir, std::slice::from_ref(&task));

        let response = run(&lister, false);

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

        let response = run_all(&projects(home.path()), lister_in(home.path()), None, false);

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

        let response = run_all(&projects(home.path()), lister_in(home.path()), None, true);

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

        let response = run_all(&projects(home.path()), lister_in(home.path()), None, false);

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

        let response = run_all(
            &projects(home.path()),
            lister_in(home.path()),
            Some("todo-cli"),
            false,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "--all lists every project; it cannot be combined with --project"
            ))
        );
    }

    fn idle(task: Task) -> TaskSummary {
        TaskSummary {
            task,
            agent_running: false,
            open_questions: 0,
            findings_awaiting_decision: 0,
        }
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
            tasks,
            error: error.map(String::from),
        }
    }

    fn projects(home: &Path) -> ProjectFinder {
        ProjectFinder::new(Arc::new(FileProjectRepository::new(home)))
    }

    fn lister_in(home: &Path) -> impl Fn(&Project) -> TaskLister {
        let home = home.to_path_buf();
        move |project| {
            let paths = FactoryPaths::at(&project.repository, home.join(&project.name));
            TaskLister::new(
                Arc::new(FileTaskRepository::new(paths.clone())),
                Arc::new(FileQuestionRepository::new(paths.clone())),
                Arc::new(FileFindingRepository::new(paths.clone())),
                TaskLocks::new(paths),
            )
        }
    }

    fn save(home: &Path, name: &str, tasks: &[Task]) {
        let repository = FileTaskRepository::new(FactoryPaths::at("/code", home.join(name)));
        tasks.iter().for_each(|task| repository.save(task).unwrap());
    }
}
