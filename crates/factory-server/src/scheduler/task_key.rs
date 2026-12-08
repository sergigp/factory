use std::path::PathBuf;

use factory_core::api::project_selector::ProjectSelector;
use serde::{Deserialize, Serialize};

/// A task of a project, by their names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskKey {
    pub project: String,
    pub task: String,
}

pub(super) fn key(project: &str, task: &str) -> TaskKey {
    TaskKey {
        project: project.to_string(),
        task: task.to_string(),
    }
}

/// The selector of a caller that works in no directory: it names its
/// project, or asks about all of them.
pub(super) fn nowhere() -> ProjectSelector {
    ProjectSelector::directory(PathBuf::new())
}
