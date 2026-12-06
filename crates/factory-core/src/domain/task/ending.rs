use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// How a closed or cancelled task ended. Wire names: merged, closed,
/// cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    Merged,
    PullRequestClosed,
    Cancelled,
}

impl Ending {
    pub const ALL: [Ending; 3] = [Ending::Merged, Ending::PullRequestClosed, Ending::Cancelled];

    /// "unknown outcome '<value>'; expected one of: merged, closed, cancelled".
    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|ending| ending.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown outcome '{value}'; expected one of: {}",
                    Self::ALL.map(Ending::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Ending::Merged => "merged",
            Ending::PullRequestClosed => "closed",
            Ending::Cancelled => "cancelled",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_ending() {
        let parsed: Vec<Ending> = ["merged", "closed", "cancelled"]
            .into_iter()
            .map(|value| Ending::parse(value).unwrap())
            .collect();

        assert_eq!(parsed, Ending::ALL.to_vec());
    }

    #[test]
    fn it_should_fail_if_ending_is_unknown() {
        assert_eq!(
            Ending::parse("lost"),
            Err(ValidationError(
                "unknown outcome 'lost'; expected one of: merged, closed, cancelled".to_string()
            ))
        );
    }
}
