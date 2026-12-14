use serde::{Deserialize, Serialize};

use super::error_message::{
    answer_error_message, comment_error_message, finding_error_message, playbook_error_message,
    project_error_message, task_error_message,
};

use crate::domain::finding::errors::FindingError;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::project::errors::ProjectError;
use crate::domain::question::errors::QuestionError;
use crate::domain::review_comment::errors::CommentError;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::{Coded, ValidationError};
use crate::domain::task::errors::{AnswerError, TaskError};

/// Every failure a command or a query can end with: a message for people
/// and the stable code of the error it comes from (see `ErrorCode`). As
/// JSON it is `{ "error": <message>, "code": <code> }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    #[serde(rename = "error")]
    pub message: String,
    pub code: ErrorCode,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code,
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
            other => Self::new(code, task_error_message(&other)),
        }
    }
}

impl From<FindingError> for ApiError {
    fn from(error: FindingError) -> Self {
        let code = error.code();
        match error {
            FindingError::Task(cause) => cause.into(),
            FindingError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, finding_error_message(&other)),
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
            other => Self::new(code, project_error_message(&other)),
        }
    }
}

impl From<PlaybookError> for ApiError {
    fn from(error: PlaybookError) -> Self {
        let code = error.code();
        match error {
            PlaybookError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, playbook_error_message(&other)),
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
            other => Self::new(code, answer_error_message(&other)),
        }
    }
}

impl From<CommentError> for ApiError {
    fn from(error: CommentError) -> Self {
        let code = error.code();
        match error {
            CommentError::Question(cause) => cause.into(),
            CommentError::Finding(cause) => cause.into(),
            CommentError::Task(cause) => cause.into(),
            CommentError::Infrastructure(cause) => cause.into(),
            other => Self::new(code, comment_error_message(&other)),
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::new(ErrorCode::Internal, format!("{error:#}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::question::question_id::QuestionId;
    use crate::domain::task::phase::Phase;
    use crate::test_support::slug;

    #[test]
    fn it_should_print_as_json_with_its_message_and_code() {
        let error = ApiError::new(ErrorCode::NotFound, "task 'add-due-dates' not found");

        assert_eq!(
            error.to_json(),
            r#"{"error":"task 'add-due-dates' not found","code":"not-found"}"#
        );
    }

    #[test]
    fn it_should_refuse_invalid_input_with_its_message() {
        assert_eq!(
            ApiError::from(ValidationError("slug is empty".to_string())),
            ApiError::new(ErrorCode::InvalidInput, "slug is empty")
        );
    }

    #[test]
    fn it_should_report_an_infrastructure_failure_as_internal_with_its_causes() {
        assert_eq!(
            ApiError::from(disk_full()),
            ApiError::new(ErrorCode::Internal, "could not write task.json: disk full")
        );
    }

    #[test]
    fn it_should_map_a_task_error() {
        let errors = [
            TaskError::NotFound(slug()),
            TaskError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(errors, [not_found(), internal()]);
    }

    #[test]
    fn it_should_map_a_finding_error_to_the_code_of_what_it_wraps() {
        let errors = [
            FindingError::NotFound(FindingId::new("F1").unwrap()),
            FindingError::Validation(ValidationError("bad id".to_string())),
            FindingError::Task(TaskError::NotFound(slug())),
            FindingError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(
            errors,
            [
                ApiError::new(ErrorCode::FindingNotFound, "finding 'F1' not found"),
                ApiError::new(ErrorCode::InvalidInput, "bad id"),
                not_found(),
                internal(),
            ]
        );
    }

    #[test]
    fn it_should_map_a_question_error_to_the_code_of_what_it_wraps() {
        let errors = [
            QuestionError::NotFound(QuestionId::new("Q1").unwrap()),
            QuestionError::Validation(ValidationError("bad id".to_string())),
            QuestionError::Task(TaskError::NotFound(slug())),
            QuestionError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(
            errors,
            [
                ApiError::new(ErrorCode::QuestionNotFound, "question 'Q1' not found"),
                ApiError::new(ErrorCode::InvalidInput, "bad id"),
                not_found(),
                internal(),
            ]
        );
    }

    #[test]
    fn it_should_map_a_project_error() {
        let errors = [
            ProjectError::NotFound("api".to_string()),
            ProjectError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(
            errors,
            [
                ApiError::new(
                    ErrorCode::ProjectNotFound,
                    "project 'api' not found; `factory projects` lists the projects the factory \
                     is set up for"
                ),
                internal(),
            ]
        );
    }

    #[test]
    fn it_should_map_a_playbook_error() {
        let errors = [
            PlaybookError::NotDeclared(Phase::Building),
            PlaybookError::NotInitialised,
            PlaybookError::Validation(ValidationError("bad name".to_string())),
            PlaybookError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(
            errors,
            [
                ApiError::new(
                    ErrorCode::PlaybookNotDeclared,
                    "no playbook declared for building; set `playbook` under [building] in the \
                     config"
                ),
                ApiError::new(
                    ErrorCode::NotInitialised,
                    "the factory is not initialised in this repository; run `factory init`"
                ),
                ApiError::new(ErrorCode::InvalidInput, "bad name"),
                internal(),
            ]
        );
    }

    #[test]
    fn it_should_map_an_answer_error_to_the_code_of_what_it_wraps() {
        let errors = [
            AnswerError::DecisionsPending {
                slug: slug(),
                findings: vec![FindingId::new("F1").unwrap()],
            },
            AnswerError::Question(QuestionError::NotFound(QuestionId::new("Q1").unwrap())),
            AnswerError::Finding(FindingError::NotFound(FindingId::new("F1").unwrap())),
            AnswerError::Task(TaskError::NotFound(slug())),
            AnswerError::Infrastructure(disk_full()),
        ]
        .map(ApiError::from);

        assert_eq!(
            errors,
            [
                ApiError::new(
                    ErrorCode::DecisionsPending,
                    "F1 wait(s) for a decision: factory answer add-due-dates F1=<fix|leave|plan|amend>"
                ),
                ApiError::new(ErrorCode::QuestionNotFound, "question 'Q1' not found"),
                ApiError::new(ErrorCode::FindingNotFound, "finding 'F1' not found"),
                not_found(),
                internal(),
            ]
        );
    }

    fn disk_full() -> anyhow::Error {
        anyhow::anyhow!("disk full").context("could not write task.json")
    }

    fn not_found() -> ApiError {
        ApiError::new(ErrorCode::NotFound, "task 'add-due-dates' not found")
    }

    fn internal() -> ApiError {
        ApiError::new(ErrorCode::Internal, "could not write task.json: disk full")
    }
}
