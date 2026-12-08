use std::path::PathBuf;

use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::init_view::InitView;

/// Sets the factory up for the repository the command line works in, or
/// for the one at `repository`, a path on the factory's machine.
pub fn run(client: &Client, repository: Option<PathBuf>) -> Result<InitView, CliError> {
    match repository {
        Some(repository) => client.execute_from(repository, Command::Init),
        None => client.execute(Command::Init),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        client, client_in, client_outside, commit_config, config_repository, some_config,
        without_playbooks,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::infrastructure::repositories::toml_config_repository::{
        ConfigRepository, TomlConfigRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};

    #[test]
    fn it_should_initialise_the_factory() {
        let dir = TestFactoryDir::new();
        let configs = Arc::new(TomlConfigRepository::new(dir.paths()));

        let response = run(&client(&dir), None);

        assert_eq!(
            response,
            Ok(InitView {
                created: true,
                base_branch: "main".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
                readiness: without_playbooks(),
            })
        );
        assert_eq!(
            configs.find().unwrap(),
            Some(FactoryConfig::initial(dir.paths().root()))
        );
    }

    #[test]
    fn it_should_initialise_the_repository_named_from_anywhere() {
        let home = tempfile::tempdir().unwrap();
        let repository = home.path().join("no-repository");
        let configs = TomlConfigRepository::new(FactoryPaths::in_home(&repository, home.path()));

        let response = run(&client_outside(home.path(), None), Some(repository.clone()));

        assert_eq!(
            response,
            Ok(InitView {
                created: true,
                base_branch: "main".to_string(),
                config_file: home
                    .path()
                    .join("no-repository/config.toml")
                    .display()
                    .to_string(),
                readiness: without_playbooks(),
            })
        );
        assert_eq!(
            configs.find().unwrap(),
            Some(FactoryConfig::initial(&repository))
        );
    }

    #[test]
    fn it_should_initialise_a_repository_with_a_config_committed_in_it() {
        let dir = TestFactoryDir::new();
        let configs = Arc::new(TomlConfigRepository::new(dir.paths()));
        commit_config(&dir, "base_branch = \"trunk\"\n");

        let response = run(&client(&dir), None);

        assert_eq!(
            response,
            Ok(InitView {
                created: true,
                base_branch: "main".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
                readiness: without_playbooks(),
            })
        );
        assert_eq!(
            configs.find().unwrap(),
            Some(FactoryConfig::initial(dir.paths().root()))
        );
    }

    #[test]
    fn it_should_refuse_a_repository_named_playbooks() {
        let home = tempfile::tempdir().unwrap();
        let repository = home.path().join("playbooks");

        let response = run(&client_in(home.path(), &repository), None);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Internal,
                format!(
                    "a repository named `playbooks` cannot be a project: {} holds the shared \
                     playbooks; rename the repository's directory",
                    home.path().join("playbooks").display()
                )
            ))
        );
        let written: Vec<_> = std::fs::read_dir(home.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(written, Vec::<std::ffi::OsString>::new());
    }

    #[test]
    fn it_should_keep_an_existing_configuration() {
        let dir = TestFactoryDir::new();
        let existing = FactoryConfig {
            base_branch: "trunk".to_string(),
            ..some_config()
        };
        let configs = config_repository(&dir, &existing);

        let response = run(&client(&dir), None);

        assert_eq!(
            response,
            Ok(InitView {
                created: false,
                base_branch: "trunk".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
                readiness: without_playbooks(),
            })
        );
        assert_eq!(configs.find().unwrap(), Some(existing));
    }
}
