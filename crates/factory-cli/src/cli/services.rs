use super::error::CliError;
use factory_core::api::Api;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::wiring::Services;

/// Opens the services of the project a command acts on, on this machine:
/// the one named with `--project`, or else the repository the command runs
/// in. Only `run` needs them, since it drives the agents in this process:
/// every other verb goes through the server.
pub fn open(api: &Api, project: &ProjectSelector) -> Result<Services, CliError> {
    api.open(project)
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::cli::test_support::{api_outside, initialise_project};

    #[test]
    fn it_should_fail_if_the_project_is_unknown() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");

        let project = ProjectSelector::directory(home.path()).named("api");

        let response = open(&api_outside(home.path()), &project).map(|_| ());

        assert_eq!(
            response,
            Err(CliError::new(
                "project-not-found",
                "project 'api' not found; `factory projects` lists the projects the factory is set up for"
            ))
        );
    }
}
