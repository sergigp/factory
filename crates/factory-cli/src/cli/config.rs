use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::config::factory_config::FactoryConfig;
use factory_core::domain::services::config_finder::{ConfigFinder, ConfigFinderApi};

/// The configuration in effect, so an agent never has to know where it is
/// stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigView {
    pub base_branch: String,
    pub planning_playbook: Option<String>,
    pub building_playbook: Option<String>,
    pub verification_playbook: Option<String>,
    pub publishing_playbook: Option<String>,
    pub build: Option<String>,
    pub test: Option<String>,
    pub lint: Option<String>,
}

pub fn run(finder: &ConfigFinder) -> Result<ConfigView, CliError> {
    Ok(finder.find()?.into())
}

impl From<FactoryConfig> for ConfigView {
    fn from(config: FactoryConfig) -> Self {
        Self {
            base_branch: config.base_branch,
            planning_playbook: config.planning.playbook,
            building_playbook: config.building.playbook,
            verification_playbook: config.verification.playbook,
            publishing_playbook: config.publishing.playbook,
            build: config.commands.build,
            test: config.commands.test,
            lint: config.commands.lint,
        }
    }
}

impl fmt::Display for ConfigView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let declared = |value: &Option<String>| value.clone().unwrap_or("(not declared)".into());
        writeln!(f, "base branch:           {}", self.base_branch)?;
        writeln!(
            f,
            "planning playbook:     {}",
            declared(&self.planning_playbook)
        )?;
        writeln!(
            f,
            "building playbook:     {}",
            declared(&self.building_playbook)
        )?;
        writeln!(
            f,
            "verification playbook: {}",
            declared(&self.verification_playbook)
        )?;
        writeln!(
            f,
            "publishing playbook:   {}",
            declared(&self.publishing_playbook)
        )?;
        writeln!(f, "build:                 {}", declared(&self.build))?;
        writeln!(f, "test:                  {}", declared(&self.test))?;
        writeln!(f, "lint:                  {}", declared(&self.lint))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{config_repository, some_config};
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::infrastructure::repositories::toml_config_repository::TomlConfigRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use std::sync::Arc;

    #[test]
    fn it_should_show_the_configuration_in_effect() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            ..some_config()
        };
        let finder = ConfigFinder::new(config_repository(&dir, &config));

        let response = run(&finder);

        assert_eq!(
            response,
            Ok(ConfigView {
                base_branch: "main".to_string(),
                planning_playbook: None,
                building_playbook: Some("rust-build".to_string()),
                verification_playbook: Some("rust-audit".to_string()),
                publishing_playbook: None,
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: Some("cargo clippy".to_string()),
            })
        );
    }

    #[test]
    fn it_should_fail_to_show_the_configuration_if_not_initialised() {
        let dir = TestFactoryDir::new();
        let finder = ConfigFinder::new(Arc::new(TomlConfigRepository::new(dir.paths())));

        assert_eq!(
            run(&finder),
            Err(CliError::new(
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }
}
