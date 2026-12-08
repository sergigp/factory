use super::question_id::QuestionId;
use super::question_status::QuestionStatus;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::{Coded, ValidationError};
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;

#[derive(Debug, thiserror::Error)]
pub enum QuestionError {
    #[error("a task in {0} cannot ask a human: no agent works in that phase")]
    NotAskable(Phase),
    #[error("question '{0}' not found")]
    NotFound(QuestionId),
    #[error("{id} is {status}, so it cannot be answered again")]
    NotOpen {
        id: QuestionId,
        status: QuestionStatus,
    },
    #[error("a question with options needs at least two; with one there is nothing to choose")]
    SingleOption,
    #[error("a question can offer at most 26 options")]
    TooManyOptions,
    #[error("the recommendation must be one of the options' letters ({available}): '{given}'")]
    UnknownRecommendation { given: String, available: String },
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl Coded for QuestionError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotAskable(_) => ErrorCode::NotAskable,
            Self::NotFound(_) => ErrorCode::QuestionNotFound,
            Self::NotOpen { .. } => ErrorCode::QuestionNotOpen,
            Self::SingleOption => ErrorCode::SingleOption,
            Self::TooManyOptions => ErrorCode::TooManyOptions,
            Self::UnknownRecommendation { .. } => ErrorCode::UnknownRecommendation,
            Self::Validation(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn it_should_give_every_question_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            QuestionError::NotAskable(Phase::Review),
            QuestionError::NotFound(id()),
            QuestionError::NotOpen {
                id: id(),
                status: QuestionStatus::Answered,
            },
            QuestionError::SingleOption,
            QuestionError::TooManyOptions,
            QuestionError::UnknownRecommendation {
                given: "c".to_string(),
                available: "a, b".to_string(),
            },
            QuestionError::Validation(ValidationError("bad".to_string())),
            QuestionError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::NotAskable,
                ErrorCode::QuestionNotFound,
                ErrorCode::QuestionNotOpen,
                ErrorCode::SingleOption,
                ErrorCode::TooManyOptions,
                ErrorCode::UnknownRecommendation,
                ErrorCode::InvalidInput,
                ErrorCode::Internal,
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_keep_the_code_of_the_task_error_it_wraps() {
        assert_eq!(
            QuestionError::Task(TaskError::NotBlocked).code(),
            ErrorCode::NotBlocked
        );
    }

    fn id() -> QuestionId {
        QuestionId::new("Q1").unwrap()
    }
}
