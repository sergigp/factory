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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_status() {
        let parsed = ["allowed", "allowed_warning", "rejected"]
            .map(|value| WindowStatus::parse(Some(value)));

        assert_eq!(
            parsed,
            [
                WindowStatus::Allowed,
                WindowStatus::AllowedWarning,
                WindowStatus::Rejected
            ]
        );
    }

    #[test]
    fn it_should_take_an_unknown_or_missing_status_as_allowed() {
        let parsed = [
            None,
            Some(""),
            Some("Rejected"),
            Some("allowed-warning"),
            Some("blocked"),
        ]
        .map(WindowStatus::parse);

        assert_eq!(parsed, [WindowStatus::Allowed; 5]);
    }

    #[test]
    fn it_should_write_a_status_as_it_parses_it() {
        let written = [
            WindowStatus::Allowed,
            WindowStatus::AllowedWarning,
            WindowStatus::Rejected,
        ]
        .map(|status| WindowStatus::parse(Some(status.as_str())));

        assert_eq!(
            written,
            [
                WindowStatus::Allowed,
                WindowStatus::AllowedWarning,
                WindowStatus::Rejected
            ]
        );
    }
}
