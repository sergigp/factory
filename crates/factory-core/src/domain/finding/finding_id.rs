use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// Names a finding within its task: `F1`, `F2`, … It never changes, so a
/// human's decision can refer to it across rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FindingId(u32);

impl FindingId {
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        value
            .strip_prefix('F')
            .filter(|digits| !digits.starts_with(['0', '+']))
            .and_then(|digits| digits.parse::<u32>().ok())
            .map(Self)
            .ok_or_else(|| {
                ValidationError(format!(
                    "a finding id is F followed by its number, like F2: '{value}'"
                ))
            })
    }

    /// The id for a new finding: one past the highest taken.
    pub fn after(taken: impl IntoIterator<Item = FindingId>) -> Self {
        Self(taken.into_iter().map(|id| id.0).max().unwrap_or(0) + 1)
    }
}

impl fmt::Display for FindingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "F{}", self.0)
    }
}

impl TryFrom<String> for FindingId {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}

impl From<FindingId> for String {
    fn from(id: FindingId) -> Self {
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_f_followed_by_a_number() {
        let ids: Vec<Result<String, ValidationError>> = ["F1", "F2", "F120"]
            .into_iter()
            .map(|value| FindingId::new(value).map(|id| id.to_string()))
            .collect();

        assert_eq!(
            ids,
            vec![
                Ok("F1".to_string()),
                Ok("F2".to_string()),
                Ok("F120".to_string())
            ]
        );
    }

    #[test]
    fn it_should_fail_if_id_is_not_f_followed_by_a_number() {
        let values = ["", "F", "2", "f2", "F0", "F02", "F+2", "F-2", "F2a", "Q2"];

        let rejected: Vec<Result<FindingId, ValidationError>> =
            values.into_iter().map(FindingId::new).collect();

        let expected: Vec<Result<FindingId, ValidationError>> = values
            .into_iter()
            .map(|value| {
                Err(ValidationError(format!(
                    "a finding id is F followed by its number, like F2: '{value}'"
                )))
            })
            .collect();
        assert_eq!(rejected, expected);
    }

    #[test]
    fn it_should_number_a_new_finding_after_the_highest_taken() {
        let id = |value: &str| FindingId::new(value).unwrap();

        assert_eq!(
            (
                FindingId::after([]),
                FindingId::after([id("F1"), id("F2")]),
                FindingId::after([id("F7"), id("F3")]),
            ),
            (id("F1"), id("F3"), id("F8"))
        );
    }
}
