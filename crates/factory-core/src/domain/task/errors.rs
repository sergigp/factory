use super::outcome::Outcome;
use super::phase::Phase;
use super::task_slug::TaskSlug;
use crate::domain::finding::errors::FindingError;
use crate::domain::question::errors::QuestionError;
use crate::domain::shared::errors::{ErrorCode, INTERNAL};

/// What a human can do about uncommitted files that stop a cancel.
pub const CANCEL_REMEDY: &str = "commit them or pass --force";
/// What a human can do about uncommitted files that stop a close.
pub const CLOSE_REMEDY: &str = "commit or delete them, then close again";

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
    #[error("no outcome reported in {0}; run `factory report` first")]
    NoOutcomeReported(Phase),
    #[error("a {0} report needs a reason; pass --reason")]
    MissingReason(Outcome),
    #[error("the task's worktree has {files} uncommitted file(s) that would be lost; {remedy}")]
    WorkWouldBeLost { files: u32, remedy: &'static str },
    #[error(
        "the pull request of '{0}' is not merged; merge it first, or drop the task with `factory cancel {0}`"
    )]
    PullRequestNotMerged(TaskSlug),
    #[error("no agent works in {0}: there is nothing to run")]
    NoAgentWorks(Phase),
    #[error("project '{project}' is not ready: {missing}")]
    ProjectNotReady { project: String, missing: String },
    #[error("an agent is already running task '{0}'")]
    AlreadyRunning(TaskSlug),
    #[error("the factory is not initialised in this repository; run `factory init`")]
    NotInitialised,
    /// code `title-failed`
    #[error("no title could be made: {0}")]
    Untitled(anyhow::Error),
    /// code `attachment-not-found`
    #[error("attachment '{name}' not found for task '{slug}'")]
    AttachmentNotFound { slug: TaskSlug, name: String },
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
    #[error("{waiting} wait(s) for a decision: factory answer {slug} {decisions}")]
    DecisionsPending {
        slug: TaskSlug,
        waiting: String,
        decisions: String,
    },
    #[error("{waiting} wait(s) for an answer: factory answer {slug} {answers}")]
    QuestionsPending {
        slug: TaskSlug,
        waiting: String,
        answers: String,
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

impl ErrorCode for TaskError {
    fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "not-found",
            Self::AlreadyExists(_) => "already-exists",
            Self::IllegalMove { .. } => "illegal-move",
            Self::InvalidOutcome { .. } => "invalid-outcome",
            Self::Blocked(_) => "blocked",
            Self::NotBlocked => "not-blocked",
            Self::NoOutcomeReported(_) => "no-outcome-reported",
            Self::MissingReason(_) => "missing-reason",
            Self::WorkWouldBeLost { .. } => "work-would-be-lost",
            Self::PullRequestNotMerged(_) => "pull-request-not-merged",
            Self::NoAgentWorks(_) => "no-agent-works",
            Self::ProjectNotReady { .. } => "project-not-ready",
            Self::AlreadyRunning(_) => "already-running",
            Self::NotInitialised => "not-initialised",
            Self::Untitled(_) => "title-failed",
            Self::AttachmentNotFound { .. } => "attachment-not-found",
            Self::RiskNotReportable(_) => "risk-not-reportable",
            Self::HumanRouteRequired(_) => "human-route-required",
            Self::Infrastructure(_) => INTERNAL,
        }
    }
}

impl ErrorCode for AnswerError {
    fn code(&self) -> &'static str {
        match self {
            Self::DecisionsPending { .. } => "decisions-pending",
            Self::QuestionsPending { .. } => "questions-pending",
            Self::Question(cause) => cause.code(),
            Self::Finding(cause) => cause.code(),
            Self::Task(cause) => cause.code(),
            Self::Infrastructure(_) => INTERNAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::question::question_id::QuestionId;

    #[test]
    fn it_should_give_every_task_error_its_own_code() {
        let codes: Vec<&str> = [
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
            TaskError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(ErrorCode::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                "not-found",
                "already-exists",
                "illegal-move",
                "invalid-outcome",
                "blocked",
                "not-blocked",
                "no-outcome-reported",
                "missing-reason",
                "work-would-be-lost",
                "pull-request-not-merged",
                "no-agent-works",
                "project-not-ready",
                "already-running",
                "not-initialised",
                "title-failed",
                "attachment-not-found",
                "internal",
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    #[test]
    fn it_should_give_every_answer_error_its_own_code() {
        let codes: Vec<&str> = [
            AnswerError::DecisionsPending {
                slug: slug(),
                waiting: "F2".to_string(),
                decisions: "F2=<fix|leave|plan>".to_string(),
            },
            AnswerError::QuestionsPending {
                slug: slug(),
                waiting: "Q1".to_string(),
                answers: "Q1=<answer>".to_string(),
            },
            AnswerError::Question(QuestionError::NotFound(QuestionId::new("Q9").unwrap())),
            AnswerError::Finding(FindingError::NotFound(FindingId::new("F9").unwrap())),
            AnswerError::Task(TaskError::NotBlocked),
            AnswerError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(ErrorCode::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                "decisions-pending",
                "questions-pending",
                "question-not-found",
                "finding-not-found",
                "not-blocked",
                "internal",
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    fn slug() -> TaskSlug {
        TaskSlug::new("add-due-dates").unwrap()
    }
}
