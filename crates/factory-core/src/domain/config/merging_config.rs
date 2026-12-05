use serde::{Deserialize, Serialize};

use crate::domain::pull_request::merge_method::MergeMethod;

/// How the factory merges a pull request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergingConfig {
    /// None: the first method the repository allows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<MergeMethod>,
}

impl MergingConfig {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}
