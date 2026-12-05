use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::complexity::Complexity;

/// The highest complexity a pull request may have to merge alone, or never.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AutoMerge {
    #[default]
    Never,
    Low,
    Medium,
    High,
}

impl AutoMerge {
    pub fn allows(self, complexity: Complexity) -> bool {
        match self {
            AutoMerge::Never => false,
            AutoMerge::Low => complexity <= Complexity::Low,
            AutoMerge::Medium => complexity <= Complexity::Medium,
            AutoMerge::High => true,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AutoMerge::Never => "never",
            AutoMerge::Low => "low",
            AutoMerge::Medium => "medium",
            AutoMerge::High => "high",
        }
    }
}

impl fmt::Display for AutoMerge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
