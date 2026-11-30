use serde::Serialize;

use factory_core::domain::project::project::Project;
use factory_core::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::phase::Phase;
use factory_core::views::task_view::TaskView;
use factory_core::wiring;

/// Everything the board shows: the phases in order, and every project with
/// its tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardView {
    pub phases: Vec<String>,
    pub projects: Vec<ProjectBoardView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectBoardView {
    pub name: String,
    pub repository: String,
    pub tasks: Vec<TaskView>,
    /// Set when this project's tasks could not be read; the other projects
    /// are still shown.
    pub error: Option<String>,
}

#[tauri::command]
pub fn show_board() -> Result<BoardView, String> {
    board(&wiring::project_finder(), wiring::task_finder)
}

fn board(
    projects: &ProjectFinder,
    task_finder: impl Fn(&Project) -> TaskFinder,
) -> Result<BoardView, String> {
    let projects = projects.list().map_err(|error| error.to_string())?;
    Ok(BoardView {
        phases: Phase::ALL.iter().map(Phase::to_string).collect(),
        projects: projects
            .into_iter()
            .map(|project| project_board(&task_finder(&project), project))
            .collect(),
    })
}

fn project_board(finder: &TaskFinder, project: Project) -> ProjectBoardView {
    let (tasks, error) = match finder.list() {
        Ok(tasks) => (tasks.into_iter().map(TaskView::from).collect(), None),
        Err(error) => (vec![], Some(error.to_string())),
    };
    ProjectBoardView {
        name: project.name,
        repository: project.repository.display().to_string(),
        tasks,
        error,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use chrono::{DateTime, Utc};
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_description::TaskDescription;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_project_repository::FileProjectRepository;
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::FactoryPaths;

    use super::*;

    #[test]
    fn it_should_show_every_project_with_its_tasks() {
        let home = tempfile::tempdir().unwrap();
        initialise(home.path(), "api", "/code/api");
        initialise(home.path(), "todo-cli", "/code/todo-cli");
        let waiting = some_task("add-due-dates", "Add due dates");
        let building = Task {
            phase: Phase::Building,
            ..some_task("json-output", "Print the list as JSON")
        };
        save(
            home.path(),
            "todo-cli",
            &[waiting.clone(), building.clone()],
        );

        let response = board(&project_finder(home.path()), task_finder_in(home.path()));

        assert_eq!(
            response,
            Ok(BoardView {
                phases: all_phases(),
                projects: vec![
                    ProjectBoardView {
                        name: "api".to_string(),
                        repository: "/code/api".to_string(),
                        tasks: vec![],
                        error: None,
                    },
                    ProjectBoardView {
                        name: "todo-cli".to_string(),
                        repository: "/code/todo-cli".to_string(),
                        tasks: vec![TaskView::from(waiting), TaskView::from(building)],
                        error: None,
                    },
                ],
            })
        );
    }

    #[test]
    fn it_should_show_an_empty_board_if_the_factory_was_never_used() {
        let home = tempfile::tempdir().unwrap();
        let missing = home.path().join("missing");

        let response = board(&project_finder(&missing), task_finder_in(&missing));

        assert_eq!(
            response,
            Ok(BoardView {
                phases: all_phases(),
                projects: vec![],
            })
        );
    }

    fn all_phases() -> Vec<String> {
        [
            "backlog",
            "planning",
            "ready-for-development",
            "building",
            "verification",
            "publishing",
            "ready-to-review",
            "merged",
            "deployed",
            "cancelled",
        ]
        .map(String::from)
        .to_vec()
    }

    fn now() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn some_task(slug: &str, description: &str) -> Task {
        Task::create(
            TaskSlug::new(slug).unwrap(),
            TaskDescription::new(description).unwrap(),
            now(),
        )
    }

    fn project_finder(home: &Path) -> ProjectFinder {
        ProjectFinder::new(Arc::new(FileProjectRepository::new(home)))
    }

    fn paths(home: &Path, project: &Project) -> FactoryPaths {
        FactoryPaths::at(&project.repository, home.join(&project.name))
    }

    fn task_finder_in(home: &Path) -> impl Fn(&Project) -> TaskFinder {
        let home = home.to_path_buf();
        move |project| TaskFinder::new(Arc::new(FileTaskRepository::new(paths(&home, project))))
    }

    fn initialise(home: &Path, name: &str, repository: &str) {
        fs::create_dir_all(home.join(name)).unwrap();
        fs::write(
            home.join(name).join("config.toml"),
            format!("repository = \"{repository}\"\nbase_branch = \"main\"\n"),
        )
        .unwrap();
    }

    fn save(home: &Path, name: &str, tasks: &[Task]) {
        let repository = FileTaskRepository::new(FactoryPaths::at("/code", home.join(name)));
        tasks.iter().for_each(|task| repository.save(task).unwrap());
    }
}
