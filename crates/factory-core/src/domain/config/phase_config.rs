use serde::{Deserialize, Serialize};

/// What a project declares for one phase.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseConfig {
    /// The name of the playbook the phase's agent follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playbook: Option<String>,
}

impl PhaseConfig {
    pub fn with_playbook(playbook: &str) -> Self {
        Self {
            playbook: Some(playbook.to_string()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.playbook.is_none()
    }
}
