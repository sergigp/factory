use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Which project a command or a query acts on: the one named, or else the
/// repository that contains the directory the caller works in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSelector {
    /// Where the caller works. A path on the machine the factory runs on.
    pub directory: PathBuf,
    /// A project's name under the factory's home. It wins over the
    /// directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl ProjectSelector {
    /// The repository that contains `directory`.
    pub fn directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
            project: None,
        }
    }

    /// The project with that name, whatever the directory.
    pub fn named(self, project: impl Into<String>) -> Self {
        Self {
            project: Some(project.into()),
            ..self
        }
    }
}
