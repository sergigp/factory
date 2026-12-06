use super::comment_id::CommentId;
use crate::domain::finding::errors::FindingError;
use crate::domain::question::errors::QuestionError;
use crate::domain::shared::errors::{ErrorCode, INTERNAL, ValidationError};
use crate::domain::task::errors::TaskError;

#[derive(Debug, thiserror::Error)]
pub enum CommentError {
    #[error("comment '{0}' not found")]
    NotFound(CommentId),
    #[error("a question outcome needs --question <id>")]
    MissingQuestion,
    #[error("a finding outcome needs --finding <id>")]
    MissingFinding,
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Question(#[from] QuestionError),
    #[error(transparent)]
    Finding(#[from] FindingError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl ErrorCode for CommentError {
    fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "comment-not-found",
            Self::MissingQuestion | Self::MissingFinding => "invalid-input",
            Self::Validation(cause) => cause.code(),
            Self::Question(cause) => cause.code(),
            Self::Finding(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => INTERNAL,
        }
    }
}
