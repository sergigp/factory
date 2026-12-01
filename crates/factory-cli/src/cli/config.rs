use std::collections::BTreeMap;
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
    /// Where a task's plan goes, relative to its worktree.
    pub plan: Option<String>,
    pub planning_playbook: Option<String>,
    pub building_playbook: Option<String>,
    pub verification_playbook: Option<String>,
    pub publishing_playbook: Option<String>,
    /// The commands declared for each phase's gate, by name. The build, test
    /// and lint commands below are added to building and verification.
    pub planning_checks: BTreeMap<String, String>,
    pub building_checks: BTreeMap<String, String>,
    pub verification_checks: BTreeMap<String, String>,
    pub publishing_checks: BTreeMap<String, String>,
    pub build: Option<String>,
    pub test: Option<String>,
    pub lint: Option<String>,
    /// The program that runs the agent of a phase.
    pub agent_command: String,
    pub agent_model: Option<String>,
    pub agent_timeout_minutes: u64,
    /// What a phase's agent may use without asking: the tools the project
    /// allows, and the programs of the commands it declared.
    pub agent_allowed_tools: Vec<String>,
}

pub fn run(finder: &ConfigFinder) -> Result<ConfigView, CliError> {
    Ok(finder.find()?.into())
}

impl From<FactoryConfig> for ConfigView {
    fn from(config: FactoryConfig) -> Self {
        let agent_allowed_tools = config.allowed_tools();
        Self {
            agent_allowed_tools,
            agent_command: config.agent.command,
            agent_model: config.agent.model,
            agent_timeout_minutes: config.agent.timeout_minutes,
            base_branch: config.base_branch,
            plan: config.planning.plan,
            planning_playbook: config.planning.playbook,
            building_playbook: config.building.playbook,
            verification_playbook: config.verification.playbook,
            publishing_playbook: config.publishing.playbook,
            planning_checks: config.planning.checks,
            building_checks: config.building.checks,
            verification_checks: config.verification.checks,
            publishing_checks: config.publishing.checks,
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
        writeln!(f, "plan:                  {}", declared(&self.plan))?;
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
        [
            ("planning", &self.planning_checks),
            ("building", &self.building_checks),
            ("verification", &self.verification_checks),
            ("publishing", &self.publishing_checks),
        ]
        .into_iter()
        .flat_map(|(phase, checks)| checks.iter().map(move |check| (phase, check)))
        .try_for_each(|(phase, (name, command))| {
            writeln!(f, "{phase} check:  {name}: {command}")
        })?;
        writeln!(f, "build:                 {}", declared(&self.build))?;
        writeln!(f, "test:                  {}", declared(&self.test))?;
        writeln!(f, "lint:                  {}", declared(&self.lint))?;
        writeln!(f, "agent command:         {}", self.agent_command)?;
        if let Some(model) = &self.agent_model {
            writeln!(f, "agent model:           {model}")?;
        }
        writeln!(
            f,
            "agent timeout:         {} minutes",
            self.agent_timeout_minutes
        )?;
        writeln!(
            f,
            "agent may use:         {}",
            self.agent_allowed_tools.join(", ")
        )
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
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            building: PhaseConfig::with_playbook("rust-build")
                .with_check("tasks done", "scripts/tasks-done {task}"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            ..some_config()
        };
        let finder = ConfigFinder::new(config_repository(&dir, &config));

        let response = run(&finder);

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
        let finder = ConfigFinder::new(Arc::new(TomlConfigRepository::new(dir.paths())));

        assert_eq!(
            run(&finder),
            Err(CliError::new(
                "not-initialised",
                "the factory is not initialised in this repository; run `factory init`"
            ))
        );
    }
}
