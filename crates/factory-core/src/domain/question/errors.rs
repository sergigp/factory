use super::question_id::QuestionId;
use super::question_status::QuestionStatus;
use crate::domain::shared::errors::{ErrorCode, INTERNAL, ValidationError};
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

impl ErrorCode for QuestionError {
    fn code(&self) -> &'static str {
        match self {
            Self::NotAskable(_) => "not-askable",
            Self::NotFound(_) => "question-not-found",
            Self::NotOpen { .. } => "question-not-open",
            Self::SingleOption => "single-option",
            Self::TooManyOptions => "too-many-options",
            Self::UnknownRecommendation { .. } => "unknown-recommendation",
            Self::Validation(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => INTERNAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn it_should_give_every_question_error_its_own_code() {
        let codes: Vec<&str> = [
            QuestionError::NotAskable(Phase::Published),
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
        .map(ErrorCode::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                "not-askable",
                "question-not-found",
                "question-not-open",
                "single-option",
                "too-many-options",
                "unknown-recommendation",
                "invalid-input",
                "internal",
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_keep_the_code_of_the_task_error_it_wraps() {
        assert_eq!(
            QuestionError::Task(TaskError::NotBlocked).code(),
            "not-blocked"
        );
    }

    fn id() -> QuestionId {
        QuestionId::new("Q1").unwrap()
    }
}
