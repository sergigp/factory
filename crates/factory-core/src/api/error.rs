use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::domain::finding::errors::FindingError;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::project::errors::ProjectError;
use crate::domain::question::errors::QuestionError;
use crate::domain::shared::errors::{ErrorCode, INTERNAL, ValidationError};
use crate::domain::task::errors::{AnswerError, TaskError};

/// The code of a log that is not one of the task's, or of a task that has
/// none.
pub const LOG_NOT_FOUND: &str = "log-not-found";

/// Every failure a command or a query can end with: a message for people
/// and the stable code of the error it comes from (see `ErrorCode`). As
/// JSON it is `{ "error": <message>, "code": <code> }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    #[serde(rename = "error")]
    pub message: String,
    pub code: Cow<'static, str>,
}

impl ApiError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: Cow::Borrowed(code),
        }
    }

    /// The error as JSON: `{"error":<message>,"code":<code>}`.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("an error always serialises")
    }
}

impl From<ValidationError> for ApiError {
    fn from(error: ValidationError) -> Self {
        Self::new(error.code(), error.0)
    }
}

impl From<TaskError> for ApiError {
    fn from(error: TaskError) -> Self {
        let code = error.code();
        match error {
            TaskError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<FindingError> for ApiError {
    fn from(error: FindingError) -> Self {
        let code = error.code();
        match error {
            FindingError::Task(cause) => cause.into(),
            FindingError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<QuestionError> for ApiError {
    fn from(error: QuestionError) -> Self {
        let code = error.code();
        match error {
            QuestionError::Task(cause) => cause.into(),
            QuestionError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<ProjectError> for ApiError {
    fn from(error: ProjectError) -> Self {
        let code = error.code();
        match error {
            ProjectError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<PlaybookError> for ApiError {
    fn from(error: PlaybookError) -> Self {
        let code = error.code();
        match error {
            PlaybookError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<AnswerError> for ApiError {
    fn from(error: AnswerError) -> Self {
        let code = error.code();
        match error {
            AnswerError::Question(cause) => cause.into(),
            AnswerError::Finding(cause) => cause.into(),
            AnswerError::Task(cause) => cause.into(),
            AnswerError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::new(INTERNAL, format!("{error:#}"))
    }
}
