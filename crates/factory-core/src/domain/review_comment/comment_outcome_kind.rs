use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::shared::errors::ValidationError;

/// What a revise agent did with a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommentOutcomeKind {
    Done,
    Question,
    FollowUp,
    Finding,
}

impl CommentOutcomeKind {
    pub const ALL: [CommentOutcomeKind; 4] = [
        CommentOutcomeKind::Done,
        CommentOutcomeKind::Question,
        CommentOutcomeKind::FollowUp,
        CommentOutcomeKind::Finding,
    ];

    pub fn parse(value: &str) -> Result<Self, ValidationError> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == value)
            .ok_or_else(|| {
                ValidationError(format!(
                    "unknown comment outcome '{value}'; expected one of: {}",
                    Self::ALL.map(CommentOutcomeKind::as_str).join(", ")
                ))
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            CommentOutcomeKind::Done => "done",
            CommentOutcomeKind::Question => "question",
            CommentOutcomeKind::FollowUp => "follow-up",
            CommentOutcomeKind::Finding => "finding",
        }
    }
}

impl fmt::Display for CommentOutcomeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
