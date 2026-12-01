use super::client::Client;
use super::error::CliError;
use factory_core::wiring::Services;

/// Opens the services of the project a command acts on: the one named with
/// `--project`, or else the repository the command runs in. Only `run`
/// needs them: every other verb goes through the API.
pub fn open(client: &Client) -> Result<Services, CliError> {
    client.services()
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::cli::test_support::{client_outside, initialise_project};

    #[test]
    fn it_should_fail_if_the_project_is_unknown() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");

        let response = open(&client_outside(home.path(), Some("api"))).map(|_| ());

        assert_eq!(
            response,
            Err(CliError::new(
                "project-not-found",
                "project 'api' not found; `factory projects` lists the projects the factory is set up for"
            ))
        );
    }
}
