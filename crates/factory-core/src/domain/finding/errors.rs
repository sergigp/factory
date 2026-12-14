use super::finding_id::FindingId;
use super::finding_status::FindingStatus;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::{Coded, ValidationError};
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;

#[derive(Debug, thiserror::Error)]
pub enum FindingError {
    #[error("findings belong to verification or revise; the task is in {0}")]
    NotInVerification(Phase),
    #[error("finding '{0}' not found")]
    NotFound(FindingId),
    #[error("a finding cannot be recorded as {0}: only a human's decision makes it so")]
    RecordedAsToFix(FindingStatus),
    #[error("a finding that needs a decision must come with its risk and a recommendation")]
    MissingAssessment,
    #[error("{id} is {status}, so that decision changes nothing")]
    NothingToDecide {
        id: FindingId,
        status: FindingStatus,
    },
    #[error(
        "{id} is {status}; only a finding a human decided to fix or amend, or a plan gap the \
         plan now closes, can be marked fixed"
    )]
    NotToFix {
        id: FindingId,
        status: FindingStatus,
    },
    #[error("a task in {0} cannot go back to planning; decide fix or leave, or record a follow-up")]
    PlanNotAllowed(Phase),
    #[error("a task in {0} cannot amend its plan; decide fix or leave, or record a follow-up")]
    AmendNotAllowed(Phase),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl Coded for FindingError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotInVerification(_) => ErrorCode::NotInVerification,
            Self::NotFound(_) => ErrorCode::FindingNotFound,
            Self::RecordedAsToFix(_) => ErrorCode::RecordedAsToFix,
            Self::MissingAssessment => ErrorCode::MissingAssessment,
            Self::NothingToDecide { .. } => ErrorCode::NothingToDecide,
            Self::NotToFix { .. } => ErrorCode::NotToFix,
            Self::PlanNotAllowed(_) | Self::AmendNotAllowed(_) => ErrorCode::PlanNotAllowed,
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
    use crate::domain::task::errors::CANCEL_REMEDY;

    #[test]
    fn it_should_give_every_finding_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            FindingError::NotInVerification(Phase::Building),
            FindingError::NotFound(id()),
            FindingError::RecordedAsToFix(FindingStatus::ToFix),
            FindingError::MissingAssessment,
            FindingError::NothingToDecide {
                id: id(),
                status: FindingStatus::Fixed,
            },
            FindingError::NotToFix {
                id: id(),
                status: FindingStatus::NeedsDecision,
            },
            FindingError::Validation(ValidationError("bad".to_string())),
            FindingError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::NotInVerification,
                ErrorCode::FindingNotFound,
                ErrorCode::RecordedAsToFix,
                ErrorCode::MissingAssessment,
                ErrorCode::NothingToDecide,
                ErrorCode::NotToFix,
                ErrorCode::InvalidInput,
                ErrorCode::Internal,
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_refuse_amend_with_the_code_of_plan() {
        assert_eq!(
            FindingError::AmendNotAllowed(Phase::Revise).code(),
            FindingError::PlanNotAllowed(Phase::Revise).code()
        );
    }

    #[test]
    fn it_should_keep_the_code_of_the_task_error_it_wraps() {
        assert_eq!(
            FindingError::Task(TaskError::WorkWouldBeLost {
                files: 3,
                remedy: CANCEL_REMEDY,
            })
            .code(),
            ErrorCode::WorkWouldBeLost
        );
    }

    fn id() -> FindingId {
        FindingId::new("F2").unwrap()
    }
}
