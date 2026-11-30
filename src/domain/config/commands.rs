use serde::{Deserialize, Serialize};

/// The commands a repository declares for the factory's gates.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commands {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lint: Option<String>,
}

impl Commands {
    pub fn is_empty(&self) -> bool {
        self.build.is_none() && self.test.is_none() && self.lint.is_none()
    }
}
