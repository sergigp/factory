use std::fmt;

use super::outcome::Outcome;
use super::phase::Phase;
use super::task_slug::TaskSlug;
use crate::domain::finding::errors::FindingError;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::question::errors::QuestionError;
use crate::domain::question::question_id::QuestionId;
use crate::domain::services::gate_checker::short;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::Coded;

/// What a human can do about uncommitted files that stop a cancel; the
/// adapter adds how to discard them.
pub const CANCEL_REMEDY: &str = "commit them";
/// What a human can do about uncommitted files that stop a close.
pub const CLOSE_REMEDY: &str = "commit or delete them, then close again";
/// What a human can do about commits on a task's branch that its pull
/// request does not have.
pub const UNPUSHED_REMEDY: &str = "push or drop them, then close again";

#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    #[error("task '{0}' not found")]
    NotFound(TaskSlug),
    #[error("task '{0}' already exists")]
    AlreadyExists(TaskSlug),
    #[error("cannot {action} a task in {phase}")]
    IllegalMove { action: &'static str, phase: Phase },
    #[error("outcome '{outcome}' is not valid in {phase}")]
    InvalidOutcome { outcome: Outcome, phase: Phase },
    #[error("task is blocked: {0}")]
    Blocked(String),
    #[error("task is not blocked")]
    NotBlocked,
    #[error("no outcome reported in {0}")]
    NoOutcomeReported(Phase),
    #[error("a {0} report needs a reason")]
    MissingReason(Outcome),
    #[error("the task's worktree has {files} uncommitted file(s) that would be lost; {remedy}")]
    WorkWouldBeLost { files: u32, remedy: &'static str },
    /// code `work-would-be-lost`: the branch is not at its pull request's
    /// head, so it may hold commits made after it.
    #[error(
        "the task's branch is at {} but its pull request at {}: commits on it would be lost; {}",
        short(.branch_head),
        short(.pull_request_head),
        UNPUSHED_REMEDY
    )]
    BranchPastPullRequest {
        branch_head: String,
        pull_request_head: String,
    },
    #[error("the pull request of '{0}' is not merged; merge it first")]
    PullRequestNotMerged(TaskSlug),
    #[error("no agent works in {0}: there is nothing to run")]
    NoAgentWorks(Phase),
    #[error("project '{project}' is not ready: {missing}")]
    ProjectNotReady { project: String, missing: String },
    #[error("an agent is already running task '{0}'")]
    AlreadyRunning(TaskSlug),
    #[error("the factory is not initialised in this repository")]
    NotInitialised,
    /// code `title-failed`
    #[error("no title could be made: {0}")]
    Untitled(anyhow::Error),
    /// code `attachment-not-found`
    #[error("attachment '{name}' not found for task '{slug}'")]
    AttachmentNotFound { slug: TaskSlug, name: String },
    /// code `log-not-found`
    #[error("log '{name}' not found for task '{slug}'")]
    LogNotFound { slug: TaskSlug, name: String },
    /// code `log-not-found`: no log is named, none is being written and
    /// the task has none.
    #[error("task '{0}' has no log to follow")]
    NoLogToFollow(TaskSlug),
    /// code `risk-not-reportable`
    #[error("complexity is reported only with done in publishing or revise; the task is in {0}")]
    RiskNotReportable(Phase),
    /// code `human-route-required`
    #[error("the route stays human: {0}")]
    HumanRouteRequired(String),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

/// What can go wrong when a human answers a task: its questions, the
/// findings they decide, or the task itself.
#[derive(Debug, thiserror::Error)]
pub enum AnswerError {
    #[error("{} wait(s) for a decision", listed(.findings))]
    DecisionsPending {
        slug: TaskSlug,
        findings: Vec<FindingId>,
    },
    #[error("{} wait(s) for an answer", listed(.questions))]
    QuestionsPending {
        slug: TaskSlug,
        questions: Vec<QuestionId>,
    },
    #[error(transparent)]
    Question(#[from] QuestionError),
    #[error(transparent)]
    Finding(#[from] FindingError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl Coded for TaskError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::AlreadyExists(_) => ErrorCode::AlreadyExists,
            Self::IllegalMove { .. } => ErrorCode::IllegalMove,
            Self::InvalidOutcome { .. } => ErrorCode::InvalidOutcome,
            Self::Blocked(_) => ErrorCode::Blocked,
            Self::NotBlocked => ErrorCode::NotBlocked,
            Self::NoOutcomeReported(_) => ErrorCode::NoOutcomeReported,
            Self::MissingReason(_) => ErrorCode::MissingReason,
            Self::WorkWouldBeLost { .. } | Self::BranchPastPullRequest { .. } => {
                ErrorCode::WorkWouldBeLost
            }
            Self::PullRequestNotMerged(_) => ErrorCode::PullRequestNotMerged,
            Self::NoAgentWorks(_) => ErrorCode::NoAgentWorks,
            Self::ProjectNotReady { .. } => ErrorCode::ProjectNotReady,
            Self::AlreadyRunning(_) => ErrorCode::AlreadyRunning,
            Self::NotInitialised => ErrorCode::NotInitialised,
            Self::Untitled(_) => ErrorCode::TitleFailed,
            Self::AttachmentNotFound { .. } => ErrorCode::AttachmentNotFound,
            Self::LogNotFound { .. } | Self::NoLogToFollow(_) => ErrorCode::LogNotFound,
            Self::RiskNotReportable(_) => ErrorCode::RiskNotReportable,
            Self::HumanRouteRequired(_) => ErrorCode::HumanRouteRequired,
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}

impl Coded for AnswerError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::DecisionsPending { .. } => ErrorCode::DecisionsPending,
            Self::QuestionsPending { .. } => ErrorCode::QuestionsPending,
            Self::Question(cause) => cause.code(),
            Self::Finding(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}

/// `F1, F2`: the ids an error names, in order.
fn listed<Id: fmt::Display>(ids: &[Id]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::question::question_id::QuestionId;

    #[test]
    fn it_should_give_every_task_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            TaskError::NotFound(slug()),
            TaskError::AlreadyExists(slug()),
            TaskError::IllegalMove {
                action: "close",
                phase: Phase::Building,
            },
            TaskError::InvalidOutcome {
                outcome: Outcome::PlanGap,
                phase: Phase::Planning,
            },
            TaskError::Blocked("plan gap".to_string()),
            TaskError::NotBlocked,
            TaskError::NoOutcomeReported(Phase::Building),
            TaskError::MissingReason(Outcome::NeedsHuman),
            TaskError::WorkWouldBeLost {
                files: 3,
                remedy: CANCEL_REMEDY,
            },
            TaskError::PullRequestNotMerged(slug()),
            TaskError::NoAgentWorks(Phase::ReadyToBuild),
            TaskError::ProjectNotReady {
                project: "todo-cli".to_string(),
                missing: "no agent".to_string(),
            },
            TaskError::AlreadyRunning(slug()),
            TaskError::NotInitialised,
            TaskError::Untitled(anyhow::anyhow!("not logged in")),
            TaskError::AttachmentNotFound {
                slug: slug(),
                name: "09-nothing.png".to_string(),
            },
            TaskError::LogNotFound {
                slug: slug(),
                name: "factory.jsonl".to_string(),
            },
            TaskError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::NotFound,
                ErrorCode::AlreadyExists,
                ErrorCode::IllegalMove,
                ErrorCode::InvalidOutcome,
                ErrorCode::Blocked,
                ErrorCode::NotBlocked,
                ErrorCode::NoOutcomeReported,
                ErrorCode::MissingReason,
                ErrorCode::WorkWouldBeLost,
                ErrorCode::PullRequestNotMerged,
                ErrorCode::NoAgentWorks,
                ErrorCode::ProjectNotReady,
                ErrorCode::AlreadyRunning,
                ErrorCode::NotInitialised,
                ErrorCode::TitleFailed,
                ErrorCode::AttachmentNotFound,
                ErrorCode::LogNotFound,
                ErrorCode::Internal,
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_say_a_task_with_no_log_to_follow_has_no_log() {
        let error = TaskError::NoLogToFollow(slug());

        assert_eq!(
            (error.code(), error.to_string()),
            (
                ErrorCode::LogNotFound,
                "task 'add-due-dates' has no log to follow".to_string()
            )
        );
    }

    #[test]
    fn it_should_say_commits_past_the_pull_request_would_be_lost() {
        let error = TaskError::BranchPastPullRequest {
            branch_head: "9e8d7c6b5a4f".to_string(),
            pull_request_head: "3f2a1c0d9e8b".to_string(),
        };

        assert_eq!(
            (error.code(), error.to_string()),
            (
                ErrorCode::WorkWouldBeLost,
                "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on it \
                 would be lost; push or drop them, then close again"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_give_every_answer_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            AnswerError::DecisionsPending {
                slug: slug(),
                findings: vec![FindingId::new("F2").unwrap()],
            },
            AnswerError::QuestionsPending {
                slug: slug(),
                questions: vec![QuestionId::new("Q1").unwrap()],
            },
            AnswerError::Question(QuestionError::NotFound(QuestionId::new("Q9").unwrap())),
            AnswerError::Finding(FindingError::NotFound(FindingId::new("F9").unwrap())),
            AnswerError::Task(TaskError::NotBlocked),
            AnswerError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::DecisionsPending,
                ErrorCode::QuestionsPending,
                ErrorCode::QuestionNotFound,
                ErrorCode::FindingNotFound,
                ErrorCode::NotBlocked,
                ErrorCode::Internal,
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    fn slug() -> TaskSlug {
        TaskSlug::new("add-due-dates").unwrap()
    }
}
