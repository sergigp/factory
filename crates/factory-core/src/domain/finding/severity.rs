use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// How much a finding matters. Ordered from the worst, so sorting findings puts
/// the ones to look at first on top.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

impl Severity {
    pub const ALL: [Severity; 4] = [
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
    ];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown severity '{value}'; expected one of: {}",
                    Self::ALL.map(Severity::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Critical => "critical",
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_severity() {
        let parsed: Vec<Result<Severity, ValidationError>> = ["critical", "high", "medium", "low"]
            .into_iter()
            .map(Severity::parse)
            .collect();

        assert_eq!(
            parsed,
            vec![
                Ok(Severity::Critical),
                Ok(Severity::High),
                Ok(Severity::Medium),
                Ok(Severity::Low)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_severity_is_unknown() {
        assert_eq!(
            Severity::parse("Unknown"),
            Err(ValidationError(
                "unknown severity 'Unknown'; expected one of: critical, high, medium, low"
                    .to_string()
            ))
        );
    }
}
