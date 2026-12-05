use indexmap::IndexMap;

use serde::{Deserialize, Serialize};

use super::phase_agent_config::PhaseAgentConfig;

/// What a project declares for one phase.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseConfig {
    /// The name of the playbook the phase's agent follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playbook: Option<String>,
    /// Commands the factory runs itself before the task may leave the
    /// phase, in the order written, by the name the gate shows them with.
    /// `{task}` in a command stands for the task's slug.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub checks: IndexMap<String, String>,
    /// Planning only: where a task's plan goes, relative to the task's
    /// worktree. `{task}` stands for the task's slug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// `[<phase>.agent]`.
    #[serde(default, skip_serializing_if = "PhaseAgentConfig::is_empty")]
    pub agent: PhaseAgentConfig,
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

    pub fn with_agent(self, agent: PhaseAgentConfig) -> Self {
        Self { agent, ..self }
    }

    pub fn is_empty(&self) -> bool {
        self.playbook.is_none()
            && self.checks.is_empty()
            && self.plan.is_none()
            && self.agent.is_empty()
    }
}
