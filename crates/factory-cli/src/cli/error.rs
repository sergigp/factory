use serde::Serialize;

use factory_core::domain::finding::errors::FindingError;
use factory_core::domain::playbook::errors::PlaybookError;
use factory_core::domain::project::errors::ProjectError;
use factory_core::domain::question::errors::QuestionError;
use factory_core::domain::shared::errors::{ErrorCode, INTERNAL, ValidationError};
use factory_core::domain::task::errors::{AnswerError, TaskError};

/// Every failure a command can end with: a message for the terminal and
/// the stable code of the error it comes from (see `ErrorCode`). With
/// `--json` it is printed as `{ "error": <message>, "code": <code> }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CliError {
    #[serde(rename = "error")]
    pub message: String,
    pub code: &'static str,
}

impl CliError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code,
        }
    }

    /// The error as `--json` prints it: `{"error":<message>,"code":<code>}`.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("an error always serialises")
    }
}

impl From<ValidationError> for CliError {
    fn from(error: ValidationError) -> Self {
        Self::new(error.code(), error.0)
    }
}

impl From<TaskError> for CliError {
    fn from(error: TaskError) -> Self {
        let code = error.code();
        match error {
            TaskError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<FindingError> for CliError {
    fn from(error: FindingError) -> Self {
        let code = error.code();
        match error {
            FindingError::Task(cause) => cause.into(),
            FindingError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<QuestionError> for CliError {
    fn from(error: QuestionError) -> Self {
        let code = error.code();
        match error {
            QuestionError::Task(cause) => cause.into(),
            QuestionError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<ProjectError> for CliError {
    fn from(error: ProjectError) -> Self {
        let code = error.code();
        match error {
            ProjectError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<PlaybookError> for CliError {
    fn from(error: PlaybookError) -> Self {
        let code = error.code();
        match error {
            PlaybookError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, other.to_string()),
        }
    }
}

impl From<AnswerError> for CliError {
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

impl From<anyhow::Error> for CliError {
    fn from(error: anyhow::Error) -> Self {
        Self::new(INTERNAL, format!("{error:#}"))
    }
}
