use std::fmt;

use serde::{Deserialize, Serialize};

/// What a task in review waits for before it can merge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewWait {
    Checks,
    Mergeability,
    Approval,
}

impl ReviewWait {
    pub fn as_str(self) -> &'static str {
        match self {
            ReviewWait::Checks => "checks",
            ReviewWait::Mergeability => "mergeability",
            ReviewWait::Approval => "approval",
        }
    }
}

impl fmt::Display for ReviewWait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
