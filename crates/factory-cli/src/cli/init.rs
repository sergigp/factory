use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::services::factory_initialiser::{
    FactoryInitialiser, FactoryInitialiserApi, Initialisation,
};
use factory_core::infrastructure::shared::factory_paths::FactoryPaths;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InitView {
    pub created: bool,
    pub base_branch: String,
    pub config_file: String,
}

pub fn run(initialiser: &FactoryInitialiser, paths: &FactoryPaths) -> Result<InitView, CliError> {
    let config_file = paths.config_file().display().to_string();
    Ok(match initialiser.initialise()? {
        Initialisation::Created(config) => InitView {
            created: true,
            base_branch: config.base_branch,
            config_file,
        },
        Initialisation::AlreadyInitialised(config) => InitView {
            created: false,
            base_branch: config.base_branch,
            config_file,
        },
    })
}

impl fmt::Display for InitView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.created {
            writeln!(
                f,
                "initialised with base branch '{}'; declare the build, test and lint \
                 commands in {}",
                self.base_branch, self.config_file
            )
        } else {
            writeln!(
                f,
                "already initialised with base branch '{}'",
                self.base_branch
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{config_repository, some_config};
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::infrastructure::repositories::toml_config_repository::{
        ConfigRepository, TomlConfigRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_initialise_the_factory() {
        let dir = TestFactoryDir::new();
        let configs = Arc::new(TomlConfigRepository::new(dir.paths()));
        let initialiser = FactoryInitialiser::new(configs.clone(), dir.paths().root());

        let response = run(&initialiser, &dir.paths());

        assert_eq!(
            response,
            Ok(InitView {
                created: true,
                base_branch: "main".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
            })
        );
        assert_eq!(
            configs.find().unwrap(),
            Some(FactoryConfig::initial(dir.paths().root()))
        );
    }

    #[test]
    fn it_should_keep_an_existing_configuration() {
        let dir = TestFactoryDir::new();
        let existing = FactoryConfig {
            base_branch: "trunk".to_string(),
            ..some_config()
        };
        let configs = config_repository(&dir, &existing);
        let initialiser = FactoryInitialiser::new(configs.clone(), dir.paths().root());

        let response = run(&initialiser, &dir.paths());

        assert_eq!(
            response,
            Ok(InitView {
                created: false,
                base_branch: "trunk".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
            })
        );
        assert_eq!(configs.find().unwrap(), Some(existing));
    }
}
