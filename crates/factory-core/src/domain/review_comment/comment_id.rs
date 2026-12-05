use std::fmt;

use serde::{Deserialize, Serialize};

use super::comment_kind::CommentKind;
use crate::domain::shared::errors::ValidationError;

/// Names a comment of a pull request: `r<n>` for an inline review comment,
/// `c<n>` for a conversation comment, `v<n>` for a review summary, `<n>`
/// being GitHub's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CommentId(String);

impl CommentId {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        let valid = value
            .strip_prefix(['r', 'c', 'v'])
            .filter(|digits| !digits.is_empty() && !digits.starts_with('0'))
            .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()));
        if valid {
            Ok(Self(value))
        } else {
            Err(ValidationError(format!(
                "a comment id is r, c or v followed by its number, like r12: '{value}'"
            )))
        }
    }

    pub fn kind(&self) -> CommentKind {
        match self.0.as_bytes().first() {
            Some(b'r') => CommentKind::Inline,
            Some(b'c') => CommentKind::Conversation,
            _ => CommentKind::Review,
        }
    }

    pub fn number(&self) -> u64 {
        self.0[1..].parse().unwrap_or(0)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CommentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for CommentId {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<CommentId> for String {
    fn from(id: CommentId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_ids_of_each_kind() {
        let ids =
            ["r12", "c7", "v345"].map(|id| CommentId::new(id).map(|id| (id.kind(), id.number())));

        assert_eq!(
            ids,
            [
                Ok((CommentKind::Inline, 12)),
                Ok((CommentKind::Conversation, 7)),
                Ok((CommentKind::Review, 345)),
            ]
        );
    }

    #[test]
    fn it_should_fail_if_the_id_is_malformed() {
        let ids = ["12", "x12", "r", "r012", "r1a", ""].map(CommentId::new);

        assert_eq!(
            ids,
            ["12", "x12", "r", "r012", "r1a", ""].map(|value| Err(ValidationError(format!(
                "a comment id is r, c or v followed by its number, like r12: '{value}'"
            ))))
        );
    }
}
