use super::comment_id::CommentId;
use crate::domain::finding::errors::FindingError;
use crate::domain::question::errors::QuestionError;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::{Coded, ValidationError};
use crate::domain::task::errors::TaskError;

#[derive(Debug, thiserror::Error)]
pub enum CommentError {
    #[error("comment '{0}' not found")]
    NotFound(CommentId),
    #[error("a question outcome needs the id of the question")]
    MissingQuestion,
    #[error("a finding outcome needs the id of the finding")]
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

impl Coded for CommentError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotFound(_) => ErrorCode::CommentNotFound,
            Self::MissingQuestion | Self::MissingFinding => ErrorCode::InvalidInput,
            Self::Validation(cause) => cause.code(),
            Self::Question(cause) => cause.code(),
            Self::Finding(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}
