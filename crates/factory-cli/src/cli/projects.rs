use super::error::CliError;
use factory_core::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use factory_core::views::project_view::ProjectListView;

pub fn run(projects: &ProjectFinder) -> Result<ProjectListView, CliError> {
    Ok(projects.list()?.into())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::initialise_project;
    use factory_core::infrastructure::repositories::file_project_repository::FileProjectRepository;
    use factory_core::views::project_view::ProjectView;

    #[test]
    fn it_should_list_every_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        initialise_project(home.path(), "api", "/code/api");
        let projects = ProjectFinder::new(Arc::new(FileProjectRepository::new(home.path())));

        let response = run(&projects);

        assert_eq!(
            response,
            Ok(ProjectListView(vec![
                project_view("api", "/code/api"),
                project_view("todo-cli", "/code/todo-cli"),
            ]))
        );
        assert_eq!(
            response.unwrap().to_string(),
            "api       /code/api\ntodo-cli  /code/todo-cli\n"
        );
    }

    #[test]
    fn it_should_list_nothing_if_the_factory_was_never_used() {
        let home = tempfile::tempdir().unwrap();
        let projects = ProjectFinder::new(Arc::new(FileProjectRepository::new(
            home.path().join("missing"),
        )));

        assert_eq!(run(&projects), Ok(ProjectListView(vec![])));
    }

    fn project_view(name: &str, repository: &str) -> ProjectView {
        ProjectView {
            name: name.to_string(),
            repository: PathBuf::from(repository).display().to_string(),
        }
    }
}
