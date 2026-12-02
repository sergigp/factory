use indexmap::IndexMap;

use serde::{Deserialize, Deserializer, Serialize};

/// What a project declares for one phase.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseConfig {
    /// The name of the playbook the phase's agent follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playbook: Option<String>,
    /// Commands the factory runs itself before the task may leave the
    /// phase, by the name the gate shows them with. `{task}` in a command
    /// stands for the task's slug.
    #[serde(
        default,
        skip_serializing_if = "IndexMap::is_empty",
        deserialize_with = "by_name"
    )]
    pub checks: IndexMap<String, String>,
    /// Planning only: where a task's plan goes, relative to the task's
    /// worktree. `{task}` stands for the task's slug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

impl PhaseConfig {
    pub fn with_playbook(playbook: &str) -> Self {
        Self {
            playbook: Some(playbook.to_string()),
            ..Self::default()
        }
    }

    pub fn with_check(self, name: &str, command: &str) -> Self {
        Self {
            checks: self
                .checks
                .into_iter()
                .chain([(name.to_string(), command.to_string())])
                .collect(),
            ..self
        }
    }

    pub fn is_empty(&self) -> bool {
        self.playbook.is_none() && self.checks.is_empty() && self.plan.is_none()
    }
}

fn by_name<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<IndexMap<String, String>, D::Error> {
    let mut checks = IndexMap::<String, String>::deserialize(deserializer)?;
    checks.sort_keys();
    Ok(checks)
}
