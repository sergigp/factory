use serde::{Deserialize, Serialize};

/// What Claude says of a usage window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowStatus {
    Allowed,
    AllowedWarning,
    Rejected,
}

impl WindowStatus {
    /// Anything else, or nothing, is `Allowed`.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("allowed_warning") => Self::AllowedWarning,
            Some("rejected") => Self::Rejected,
            _ => Self::Allowed,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::AllowedWarning => "allowed_warning",
            Self::Rejected => "rejected",
        }
    }
}
