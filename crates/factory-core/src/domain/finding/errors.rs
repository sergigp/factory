use super::finding_id::FindingId;
use super::finding_status::FindingStatus;
use crate::domain::shared::errors::ValidationError;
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
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}
