use factory_core::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use factory_core::views::project_view::ProjectView;
use factory_core::wiring;

/// Every repository the factory is set up for.
#[tauri::command]
pub fn list_projects() -> Result<Vec<ProjectView>, String> {
    list(&wiring::project_finder())
}

fn list(finder: &ProjectFinder) -> Result<Vec<ProjectView>, String> {
    finder
        .list()
        .map(|projects| projects.into_iter().map(ProjectView::from).collect())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::Arc;

    use factory_core::infrastructure::repositories::file_project_repository::FileProjectRepository;

    use super::*;

    #[test]
    fn it_should_list_the_projects() {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("todo-cli")).unwrap();
        fs::write(
            home.path().join("todo-cli/config.toml"),
            "repository = \"/code/todo-cli\"\nbase_branch = \"main\"\n",
        )
        .unwrap();
        let finder = ProjectFinder::new(Arc::new(FileProjectRepository::new(home.path())));

        let response = list(&finder);

        assert_eq!(
            response,
            Ok(vec![ProjectView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
            }])
        );
    }

    #[test]
    fn it_should_list_nothing_if_the_factory_was_never_used() {
        let home = tempfile::tempdir().unwrap();
        let finder = ProjectFinder::new(Arc::new(FileProjectRepository::new(
            home.path().join("missing"),
        )));

        assert_eq!(list(&finder), Ok(vec![]));
    }
}
