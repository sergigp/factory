use serde::{Deserialize, Serialize};

use super::commands::Commands;
use crate::domain::gate::check::Check;

/// What a repository tells the factory about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactoryConfig {
    pub base_branch: String,
    /// Read by the verification skill; the binary never runs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit_command: Option<String>,
    /// Where task worktrees go. Defaults to `~/.factory/worktrees/<repository>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktrees_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Commands::is_empty")]
    pub commands: Commands,
}

impl FactoryConfig {
    pub fn initial() -> Self {
        Self {
            base_branch: "main".to_string(),
            audit_command: None,
            worktrees_dir: None,
            commands: Commands::default(),
        }
    }

    /// Building must leave the build, the tests and the lint passing.
    pub fn building_checks(&self) -> Vec<Check> {
        declared(&[
            ("build", &self.commands.build),
            ("test", &self.commands.test),
            ("lint", &self.commands.lint),
        ])
    }

    /// Verification may edit code, so the build and the tests are run again.
    pub fn verification_checks(&self) -> Vec<Check> {
        declared(&[
            ("build", &self.commands.build),
            ("test", &self.commands.test),
        ])
    }
}

fn declared(commands: &[(&str, &Option<String>)]) -> Vec<Check> {
    commands
        .iter()
        .filter_map(|(name, command)| command.as_ref().map(|command| Check::new(name, command)))
        .collect()
}
