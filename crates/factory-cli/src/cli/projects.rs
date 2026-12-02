use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::project_view::ProjectListView;

pub fn run(client: &Client) -> Result<ProjectListView, CliError> {
    client.query(Query::Projects)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::cli::init;
    use crate::cli::test_support::{
        client, client_outside, commit_config, initialise_project, without_playbooks,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    use factory_core::views::project_view::ProjectView;

    #[test]
    fn it_should_list_every_project() {
        let home = tempfile::tempdir().unwrap();
        initialise_project(home.path(), "todo-cli", "/code/todo-cli");
        initialise_project(home.path(), "api", "/code/api");

        let response = run(&client_outside(home.path(), None));

        assert_eq!(
            response,
            Ok(ProjectListView(vec![
                project_view("api", "/code/api"),
                project_view("todo-cli", "/code/todo-cli"),
            ]))
        );
        let not_ready: String = without_playbooks()
            .missing
            .iter()
            .map(|item| format!("    - {item}\n"))
            .collect();
        assert_eq!(
            response.unwrap().to_string(),
            format!(
                "api       /code/api\n  not ready:\n{not_ready}todo-cli  /code/todo-cli\n  not \
                 ready:\n{not_ready}"
            )
        );
    }

    #[test]
    fn it_should_list_a_project_initialised_beside_a_committed_config() {
        let dir = TestFactoryDir::new();
        commit_config(&dir, "base_branch = \"trunk\"\n");
        init::run(&client(&dir), None).unwrap();

        let response = run(&client_outside(&dir.home(), None));

        assert_eq!(
            response,
            Ok(ProjectListView(vec![project_view(
                "repository",
                &dir.paths().root().display().to_string()
            )]))
        );
    }

    #[test]
    fn it_should_list_nothing_if_the_factory_was_never_used() {
        let home = tempfile::tempdir().unwrap();
        let client = client_outside(&home.path().join("missing"), None);

        assert_eq!(run(&client), Ok(ProjectListView(vec![])));
    }

    fn project_view(name: &str, repository: &str) -> ProjectView {
        ProjectView {
            name: name.to_string(),
            repository: PathBuf::from(repository).display().to_string(),
            readiness: without_playbooks(),
        }
    }
}
