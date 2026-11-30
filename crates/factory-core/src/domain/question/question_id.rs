use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// Names a question within its task: `Q1`, `Q2`, … It never changes, so a
/// human's answer can refer to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct QuestionId(u32);

impl QuestionId {
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        value
            .strip_prefix('Q')
            .filter(|digits| !digits.starts_with(['0', '+']))
            .and_then(|digits| digits.parse::<u32>().ok())
            .map(Self)
            .ok_or_else(|| {
                ValidationError(format!(
                    "a question id is Q followed by its number, like Q2: '{value}'"
                ))
            })
    }

    /// The id for a new question: one past the highest taken.
    pub fn after(taken: impl IntoIterator<Item = QuestionId>) -> Self {
        Self(taken.into_iter().map(|id| id.0).max().unwrap_or(0) + 1)
    }
}

impl fmt::Display for QuestionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Q{}", self.0)
    }
}

impl TryFrom<String> for QuestionId {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}

impl From<QuestionId> for String {
    fn from(id: QuestionId) -> Self {
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_q_followed_by_a_number() {
        let ids: Vec<Result<String, ValidationError>> = ["Q1", "Q2", "Q120"]
            .into_iter()
            .map(|value| QuestionId::new(value).map(|id| id.to_string()))
            .collect();

        assert_eq!(
            ids,
            vec![
                Ok("Q1".to_string()),
                Ok("Q2".to_string()),
                Ok("Q120".to_string())
            ]
        );
    }

    #[test]
    fn it_should_fail_if_id_is_not_q_followed_by_a_number() {
        let values = ["", "Q", "2", "q2", "Q0", "Q02", "Q+2", "Q-2", "Q2a", "F2"];

        let rejected: Vec<Result<QuestionId, ValidationError>> =
            values.into_iter().map(QuestionId::new).collect();

        let expected: Vec<Result<QuestionId, ValidationError>> = values
            .into_iter()
            .map(|value| {
                Err(ValidationError(format!(
                    "a question id is Q followed by its number, like Q2: '{value}'"
                )))
            })
            .collect();
        assert_eq!(rejected, expected);
    }

    #[test]
    fn it_should_number_a_new_question_after_the_highest_taken() {
        let id = |value: &str| QuestionId::new(value).unwrap();

        assert_eq!(
            (
                QuestionId::after([]),
                QuestionId::after([id("Q1"), id("Q2")]),
                QuestionId::after([id("Q7"), id("Q3")]),
            ),
            (id("Q1"), id("Q3"), id("Q8"))
        );
    }
}
