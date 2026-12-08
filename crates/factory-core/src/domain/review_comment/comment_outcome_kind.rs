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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_every_comment_outcome() {
        let parsed: Vec<Result<CommentOutcomeKind, ValidationError>> =
            ["done", "question", "follow-up", "finding"]
                .into_iter()
                .map(CommentOutcomeKind::parse)
                .collect();

        assert_eq!(
            parsed,
            vec![
                Ok(CommentOutcomeKind::Done),
                Ok(CommentOutcomeKind::Question),
                Ok(CommentOutcomeKind::FollowUp),
                Ok(CommentOutcomeKind::Finding),
            ]
        );
    }

    #[test]
    fn it_should_fail_if_comment_outcome_is_unknown() {
        let values = [
            "",
            "Done",
            "follow_up",
            "followup",
            " done",
            "finding ",
            "answer",
        ];
        let rejected: Vec<Result<CommentOutcomeKind, ValidationError>> =
            values.into_iter().map(CommentOutcomeKind::parse).collect();

        assert_eq!(
            rejected,
            values
                .into_iter()
                .map(|value| Err(ValidationError(format!(
                    "unknown comment outcome '{value}'; expected one of: \
                     done, question, follow-up, finding"
                ))))
                .collect::<Vec<_>>()
        );
    }
}
