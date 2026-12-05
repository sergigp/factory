use super::finding_id::FindingId;
use super::finding_status::FindingStatus;
use crate::domain::shared::errors::{ErrorCode, INTERNAL, ValidationError};
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;

#[derive(Debug, thiserror::Error)]
pub enum FindingError {
    #[error("findings belong to verification; the task is in {0}")]
    NotInVerification(Phase),
    #[error("finding '{0}' not found")]
    NotFound(FindingId),
    #[error("a finding cannot be recorded as to-fix: only a human's decision makes it so")]
    RecordedAsToFix,
    #[error("a finding that needs a decision must come with --risk and --recommendation")]
    MissingAssessment,
    #[error("{id} is {status}, so that decision changes nothing")]
    NothingToDecide {
        id: FindingId,
        status: FindingStatus,
    },
    #[error(
        "{id} is {status}; only a finding a human decided to fix, or a plan gap the plan now \
         closes, can be marked fixed"
    )]
    NotToFix {
        id: FindingId,
        status: FindingStatus,
    },
    #[error("a task in {0} cannot go back to planning; decide fix or leave, or record a follow-up")]
    PlanNotAllowed(Phase),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl ErrorCode for FindingError {
    fn code(&self) -> &'static str {
        match self {
            Self::NotInVerification(_) => "not-in-verification",
            Self::NotFound(_) => "finding-not-found",
            Self::RecordedAsToFix => "recorded-as-to-fix",
            Self::MissingAssessment => "missing-assessment",
            Self::NothingToDecide { .. } => "nothing-to-decide",
            Self::NotToFix { .. } => "not-to-fix",
            Self::PlanNotAllowed(_) => "plan-not-allowed",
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
    use crate::domain::task::errors::CANCEL_REMEDY;

    #[test]
    fn it_should_give_every_finding_error_its_own_code() {
        let codes: Vec<&str> = [
            FindingError::NotInVerification(Phase::Building),
            FindingError::NotFound(id()),
            FindingError::RecordedAsToFix,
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
        .map(ErrorCode::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                "not-in-verification",
                "finding-not-found",
                "recorded-as-to-fix",
                "missing-assessment",
                "nothing-to-decide",
                "not-to-fix",
                "invalid-input",
                "internal",
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_keep_the_code_of_the_task_error_it_wraps() {
        assert_eq!(
            FindingError::Task(TaskError::WorkWouldBeLost {
                files: 3,
                remedy: CANCEL_REMEDY,
            })
            .code(),
            "work-would-be-lost"
        );
    }

    fn id() -> FindingId {
        FindingId::new("F2").unwrap()
    }
}
