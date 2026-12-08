use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A stable, kebab-case name for a kind of refusal, so a program can tell
/// one refusal from another without reading its message. On the wire it is
/// the `code` of `{ "error": <message>, "code": <code> }`.
///
/// Codes are a contract: once written, a code is never renamed or reused
/// for something else. Messages are written for people and may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// A failure nobody refused on purpose: a file that could not be read,
    /// a failed `git` or `gh` call, any infrastructure error.
    Internal,
    InvalidInput,
    /// A request a stopping server refuses: it may be asked again once the
    /// server is back.
    ServerStopping,
    OriginNotAllowed,
    HostNotAllowed,
    /// The task, a route, or a verb of a task that does not exist.
    NotFound,
    ProjectNotFound,
    QuestionNotFound,
    FindingNotFound,
    PlaybookNotFound,
    /// A log that is not one of the task's, or of a task that has none.
    LogNotFound,
    AttachmentNotFound,
    CommentNotFound,
    NotInRepository,
    AlreadyExists,
    IllegalMove,
    InvalidOutcome,
    Blocked,
    NotBlocked,
    NoOutcomeReported,
    MissingReason,
    WorkWouldBeLost,
    PullRequestNotMerged,
    NoAgentWorks,
    ProjectNotReady,
    AlreadyRunning,
    NotInitialised,
    TitleFailed,
    RiskNotReportable,
    HumanRouteRequired,
    DecisionsPending,
    QuestionsPending,
    NotAskable,
    QuestionNotOpen,
    SingleOption,
    TooManyOptions,
    UnknownRecommendation,
    NotInVerification,
    RecordedAsToFix,
    MissingAssessment,
    NothingToDecide,
    NotToFix,
    PlanNotAllowed,
    PlaybookNotDeclared,
    PlaybookWrongPhase,
    /// A command that found no factory server to talk to. Only the command
    /// line says it.
    ServerUnreachable,
    /// A factory server that speaks another version of the API. Only the
    /// command line says it.
    ApiVersionMismatch,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 47] = [
        ErrorCode::Internal,
        ErrorCode::InvalidInput,
        ErrorCode::ServerStopping,
        ErrorCode::OriginNotAllowed,
        ErrorCode::HostNotAllowed,
        ErrorCode::NotFound,
        ErrorCode::ProjectNotFound,
        ErrorCode::QuestionNotFound,
        ErrorCode::FindingNotFound,
        ErrorCode::PlaybookNotFound,
        ErrorCode::LogNotFound,
        ErrorCode::AttachmentNotFound,
        ErrorCode::CommentNotFound,
        ErrorCode::NotInRepository,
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
        ErrorCode::RiskNotReportable,
        ErrorCode::HumanRouteRequired,
        ErrorCode::DecisionsPending,
        ErrorCode::QuestionsPending,
        ErrorCode::NotAskable,
        ErrorCode::QuestionNotOpen,
        ErrorCode::SingleOption,
        ErrorCode::TooManyOptions,
        ErrorCode::UnknownRecommendation,
        ErrorCode::NotInVerification,
        ErrorCode::RecordedAsToFix,
        ErrorCode::MissingAssessment,
        ErrorCode::NothingToDecide,
        ErrorCode::NotToFix,
        ErrorCode::PlanNotAllowed,
        ErrorCode::PlaybookNotDeclared,
        ErrorCode::PlaybookWrongPhase,
        ErrorCode::ServerUnreachable,
        ErrorCode::ApiVersionMismatch,
    ];

    /// The code on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Internal => "internal",
            ErrorCode::InvalidInput => "invalid-input",
            ErrorCode::ServerStopping => "server-stopping",
            ErrorCode::OriginNotAllowed => "origin-not-allowed",
            ErrorCode::HostNotAllowed => "host-not-allowed",
            ErrorCode::NotFound => "not-found",
            ErrorCode::ProjectNotFound => "project-not-found",
            ErrorCode::QuestionNotFound => "question-not-found",
            ErrorCode::FindingNotFound => "finding-not-found",
            ErrorCode::PlaybookNotFound => "playbook-not-found",
            ErrorCode::LogNotFound => "log-not-found",
            ErrorCode::AttachmentNotFound => "attachment-not-found",
            ErrorCode::CommentNotFound => "comment-not-found",
            ErrorCode::NotInRepository => "not-in-repository",
            ErrorCode::AlreadyExists => "already-exists",
            ErrorCode::IllegalMove => "illegal-move",
            ErrorCode::InvalidOutcome => "invalid-outcome",
            ErrorCode::Blocked => "blocked",
            ErrorCode::NotBlocked => "not-blocked",
            ErrorCode::NoOutcomeReported => "no-outcome-reported",
            ErrorCode::MissingReason => "missing-reason",
            ErrorCode::WorkWouldBeLost => "work-would-be-lost",
            ErrorCode::PullRequestNotMerged => "pull-request-not-merged",
            ErrorCode::NoAgentWorks => "no-agent-works",
            ErrorCode::ProjectNotReady => "project-not-ready",
            ErrorCode::AlreadyRunning => "already-running",
            ErrorCode::NotInitialised => "not-initialised",
            ErrorCode::TitleFailed => "title-failed",
            ErrorCode::RiskNotReportable => "risk-not-reportable",
            ErrorCode::HumanRouteRequired => "human-route-required",
            ErrorCode::DecisionsPending => "decisions-pending",
            ErrorCode::QuestionsPending => "questions-pending",
            ErrorCode::NotAskable => "not-askable",
            ErrorCode::QuestionNotOpen => "question-not-open",
            ErrorCode::SingleOption => "single-option",
            ErrorCode::TooManyOptions => "too-many-options",
            ErrorCode::UnknownRecommendation => "unknown-recommendation",
            ErrorCode::NotInVerification => "not-in-verification",
            ErrorCode::RecordedAsToFix => "recorded-as-to-fix",
            ErrorCode::MissingAssessment => "missing-assessment",
            ErrorCode::NothingToDecide => "nothing-to-decide",
            ErrorCode::NotToFix => "not-to-fix",
            ErrorCode::PlanNotAllowed => "plan-not-allowed",
            ErrorCode::PlaybookNotDeclared => "playbook-not-declared",
            ErrorCode::PlaybookWrongPhase => "playbook-wrong-phase",
            ErrorCode::ServerUnreachable => "server-unreachable",
            ErrorCode::ApiVersionMismatch => "api-version-mismatch",
        }
    }

    /// The code a wire string names, if it is one this build knows.
    pub fn parse(value: &str) -> Option<ErrorCode> {
        ErrorCode::ALL
            .into_iter()
            .find(|code| code.as_str() == value)
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        ErrorCode::parse(&value)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown error code '{value}'")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_back_every_code_from_its_wire_string() {
        let parsed: Vec<Option<ErrorCode>> = ErrorCode::ALL
            .iter()
            .map(|code| ErrorCode::parse(code.as_str()))
            .collect();

        assert_eq!(parsed, ErrorCode::ALL.map(Some).to_vec());
    }

    #[test]
    fn it_should_not_parse_a_code_it_does_not_know() {
        assert_eq!(ErrorCode::parse("no-such-code"), None);
    }

    #[test]
    fn it_should_give_every_code_its_own_wire_string() {
        let mut strings: Vec<&str> = ErrorCode::ALL.iter().map(|code| code.as_str()).collect();
        strings.sort_unstable();
        strings.dedup();

        assert_eq!(strings.len(), ErrorCode::ALL.len());
    }

    #[test]
    fn it_should_serialise_as_its_wire_string() {
        assert_eq!(
            serde_json::to_string(&ErrorCode::PullRequestNotMerged).unwrap(),
            r#""pull-request-not-merged""#
        );
    }

    #[test]
    fn it_should_deserialise_from_its_wire_string() {
        assert_eq!(
            serde_json::from_str::<ErrorCode>(r#""project-not-ready""#).unwrap(),
            ErrorCode::ProjectNotReady
        );
    }
}
