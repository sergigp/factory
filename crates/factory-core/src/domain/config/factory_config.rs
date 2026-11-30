use std::path::Path;

use serde::{Deserialize, Serialize};

use super::commands::Commands;
use super::phase_config::PhaseConfig;
use crate::domain::gate::check::Check;
use crate::domain::task::phase::Phase;

/// What a project tells the factory about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactoryConfig {
    /// The main checkout this configuration belongs to. Two repositories
    /// with the same directory name would otherwise share a project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub base_branch: String,
    /// Where task worktrees go. Defaults to `~/.factory/<project>/worktrees`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktrees_dir: Option<String>,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub planning: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub building: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub verification: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub publishing: PhaseConfig,
    #[serde(default, skip_serializing_if = "Commands::is_empty")]
    pub commands: Commands,
}

impl FactoryConfig {
    pub fn initial(repository: &Path) -> Self {
        Self {
            repository: Some(repository.display().to_string()),
            base_branch: "main".to_string(),
            worktrees_dir: None,
            planning: PhaseConfig::default(),
            building: PhaseConfig::default(),
            verification: PhaseConfig::default(),
            publishing: PhaseConfig::default(),
            commands: Commands::default(),
        }
    }

    /// The name of the playbook declared for the phase, if any.
    pub fn playbook_for(&self, phase: Phase) -> Option<&str> {
        let declared = match phase {
            Phase::Planning => &self.planning,
            Phase::Building => &self.building,
            Phase::Verification => &self.verification,
            Phase::Publishing => &self.publishing,
            _ => return None,
        };
        declared.playbook.as_deref()
    }

    /// Building must leave the build, the tests and the lint passing.
    pub fn building_checks(&self) -> Vec<Check> {
        declared(&[
            ("build", &self.commands.build),
            ("test", &self.commands.test),
            ("lint", &self.commands.lint),
        ])
    }

    /// Verification may edit code, so the same commands are run again.
    pub fn verification_checks(&self) -> Vec<Check> {
        self.building_checks()
    }
}

fn declared(commands: &[(&str, &Option<String>)]) -> Vec<Check> {
    commands
        .iter()
        .filter_map(|(name, command)| command.as_ref().map(|command| Check::new(name, command)))
        .collect()
}
