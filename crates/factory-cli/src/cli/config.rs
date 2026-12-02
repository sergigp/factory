use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::config_view::ConfigView;

pub fn run(client: &Client) -> Result<ConfigView, CliError> {
    client.query(Query::Config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{client, commit_config, config_repository, some_config};
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use std::collections::BTreeMap;

    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_show_the_configuration_in_effect() {
        let dir = TestFactoryDir::new();
        let config = FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            building: PhaseConfig::with_playbook("rust-build")
                .with_check("tasks done", "scripts/tasks-done {task}"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            ..some_config()
        };
        config_repository(&dir, &config);

        let response = run(&client(&dir));

        assert_eq!(
            response,
            Ok(ConfigView {
                base_branch: "main".to_string(),
                plan: Some("openspec/changes/{task}".to_string()),
                planning_playbook: None,
                building_playbook: Some("rust-build".to_string()),
                verification_playbook: Some("rust-audit".to_string()),
                publishing_playbook: None,
                planning_checks: BTreeMap::new(),
                building_checks: BTreeMap::from([(
                    "tasks done".to_string(),
                    "scripts/tasks-done {task}".to_string()
                )]),
                verification_checks: BTreeMap::new(),
                publishing_checks: BTreeMap::new(),
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: Some("cargo clippy".to_string()),
                agent_command: "claude".to_string(),
                agent_model: None,
                agent_timeout_minutes: 60,
                agent_allowed_tools: [
                    "Read",
                    "Edit",
                    "Write",
                    "Glob",
                    "Grep",
                    "Bash(git *)",
                    "Bash(gh *)",
                    "Bash(factory *)",
                    "Bash(openspec *)",
                    "Bash(scripts/tasks-done *)",
                    "Bash(cargo *)",
                ]
                .map(String::from)
                .to_vec(),
            })
        );
    }

    #[test]
    fn it_should_fail_to_show_the_configuration_if_not_initialised() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir)),
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }

    #[test]
    fn it_should_show_the_project_home_config_over_a_committed_one() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        commit_config(&dir, "base_branch = \"trunk\"\n");

        let response = run(&client(&dir));

        assert_eq!(response, Ok(ConfigView::from(some_config())));
    }

    #[test]
    fn it_should_fail_as_not_initialised_with_only_a_committed_config() {
        let dir = TestFactoryDir::new();
        commit_config(&dir, "base_branch = \"trunk\"\n");

        assert_eq!(
            run(&client(&dir)),
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }
}
