use std::fmt;

use serde::{Deserialize, Serialize};

/// Why a task in review goes to a revise round. Ordered as a round lists
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviseReason {
    Rebase,
    Ci,
    Comments,
}

impl ReviseReason {
    pub fn as_str(self) -> &'static str {
        match self {
            ReviseReason::Rebase => "rebase",
            ReviseReason::Ci => "ci",
            ReviseReason::Comments => "comments",
        }
    }
}

impl fmt::Display for ReviseReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
