use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// How hard a pull request is to judge, as the agent that reported it says.
/// Ordered from the lowest, so the highest ever reported is the max.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Complexity {
    Low,
    Medium,
    High,
}

impl Complexity {
    pub const ALL: [Complexity; 3] = [Complexity::Low, Complexity::Medium, Complexity::High];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown complexity '{value}'; expected one of: {}",
                    Self::ALL.map(Complexity::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Complexity::Low => "low",
            Complexity::Medium => "medium",
            Complexity::High => "high",
        }
    }
}

impl fmt::Display for Complexity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_complexity() {
        let parsed = ["low", "medium", "high"].map(Complexity::parse);

        assert_eq!(
            parsed,
            [
                Ok(Complexity::Low),
                Ok(Complexity::Medium),
                Ok(Complexity::High)
            ]
        );
    }

    #[test]
    fn it_should_fail_if_complexity_is_unknown() {
        let parsed = Complexity::parse("huge");

        assert_eq!(
            parsed,
            Err(ValidationError(
                "unknown complexity 'huge'; expected one of: low, medium, high".to_string()
            ))
        );
    }
}
