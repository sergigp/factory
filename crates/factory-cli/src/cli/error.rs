use factory_core::domain::finding::errors::FindingError;
use factory_core::domain::project::errors::ProjectError;
use factory_core::domain::question::errors::QuestionError;
use factory_core::domain::shared::errors::ValidationError;
use factory_core::domain::task::errors::{AnswerError, TaskError};

/// Every failure a command can end with: a message for the terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    pub message: String,
}

impl CliError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<ValidationError> for CliError {
    fn from(error: ValidationError) -> Self {
        Self::new(error.0)
    }
}

impl From<TaskError> for CliError {
    fn from(error: TaskError) -> Self {
        match error {
            TaskError::Infrastructure(cause) => Self::new(format!("{cause:#}")),
            other => Self::new(other.to_string()),
        }
    }
}

impl From<FindingError> for CliError {
    fn from(error: FindingError) -> Self {
        match error {
            FindingError::Task(cause) => cause.into(),
            FindingError::Infrastructure(cause) => Self::new(format!("{cause:#}")),
            other => Self::new(other.to_string()),
        }
    }
}

impl From<QuestionError> for CliError {
    fn from(error: QuestionError) -> Self {
        match error {
            QuestionError::Task(cause) => cause.into(),
            QuestionError::Infrastructure(cause) => Self::new(format!("{cause:#}")),
            other => Self::new(other.to_string()),
        }
    }
}

impl From<ProjectError> for CliError {
    fn from(error: ProjectError) -> Self {
        match error {
            ProjectError::Infrastructure(cause) => Self::new(format!("{cause:#}")),
            other => Self::new(other.to_string()),
        }
    }
}

impl From<AnswerError> for CliError {
    fn from(error: AnswerError) -> Self {
        match error {
            AnswerError::Question(cause) => cause.into(),
            AnswerError::Finding(cause) => cause.into(),
            AnswerError::Task(cause) => cause.into(),
            AnswerError::Infrastructure(cause) => Self::new(format!("{cause:#}")),
            other => Self::new(other.to_string()),
        }
    }
}

impl From<anyhow::Error> for CliError {
    fn from(error: anyhow::Error) -> Self {
        Self::new(format!("{error:#}"))
    }
}
