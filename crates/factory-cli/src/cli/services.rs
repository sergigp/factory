use std::path::Path;

use super::error::CliError;
use factory_core::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use factory_core::infrastructure::shared::repository_root;
use factory_core::wiring::Services;

/// Opens the services of the project a command acts on: the one named with
/// `--project`, or else the repository the command runs in.
pub fn open(
    projects: &ProjectFinder,
    project: Option<&str>,
    cwd: &Path,
) -> Result<Services, CliError> {
    match project {
        Some(name) => Ok(Services::open_project(&projects.find(name)?)?),
        None => open_repository(cwd),
    }
}

/// Opens the services of the repository the command runs in.
pub fn open_repository(cwd: &Path) -> Result<Services, CliError> {
    repository_root::find(cwd).map_err(|_| {
        CliError::new(format!(
            "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
            cwd.display()
        ))
    })?;
    Ok(Services::open(cwd)?)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::initialise_project;
    use factory_core::infrastructure::repositories::file_project_repository::FileProjectRepository;

    #[test]
    fn it_should_fail_if_the_project_is_unknown() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        let projects = ProjectFinder::new(Arc::new(FileProjectRepository::new(home.path())));

        let response = open(&projects, Some("api"), home.path()).map(|_| ());

        assert_eq!(
            response,
            Err(CliError::new(
                "project 'api' not found; `factory projects` lists the projects the factory is set up for"
            ))
        );
    }

    #[test]
    fn it_should_fail_outside_a_repository_without_a_project() {
        let home = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let projects = ProjectFinder::new(Arc::new(FileProjectRepository::new(home.path())));

        let response = open(&projects, None, outside.path()).map(|_| ());

        assert_eq!(
            response,
            Err(CliError::new(format!(
                "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
                outside.path().display()
            )))
        );
    }
}
