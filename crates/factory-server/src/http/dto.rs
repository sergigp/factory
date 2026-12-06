//! What requests carry, beyond the core's own inputs, and what `version`
//! answers. Every other answer is one of the core's views.

use std::path::PathBuf;

use factory_core::api::command::{FindingDecision, QuestionAnswer};
use serde::{Deserialize, Serialize};

/// `GET /version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionView {
    /// The version of the server's binary.
    pub version: String,
    /// The version of the HTTP API it serves.
    pub api_version: u32,
}

/// `POST /projects`: the repository to set the factory up for, a path on
/// the server's machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitRequest {
    pub repository: PathBuf,
}

/// `POST /projects/{p}/tasks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddRequest {
    pub description: String,
    #[serde(default)]
    pub slug: Option<String>,
}

/// `POST …/edit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditRequest {
    pub description: String,
}

/// `POST …/feedback`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackRequest {
    pub text: String,
}

/// `POST …/answer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerRequest {
    #[serde(default)]
    pub answers: Vec<QuestionAnswer>,
    #[serde(default)]
    pub decisions: Vec<FindingDecision>,
    #[serde(default)]
    pub comment: Option<String>,
}

/// `POST …/cancel`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelRequest {
    /// Discard uncommitted files in the task's worktree.
    #[serde(default)]
    pub force: bool,
}

/// `POST …/report`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportRequest {
    pub outcome: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub complexity: Option<String>,
    #[serde(default)]
    pub complexity_reason: Option<String>,
    #[serde(default)]
    pub deploy_steps: bool,
    #[serde(default)]
    pub manual_rollback: bool,
}

/// `POST …/route`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteRequest {
    pub route: String,
    #[serde(default)]
    pub reason: Option<String>,
}

/// `POST …/comments/{comment}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentOutcomeRequest {
    pub outcome: String,
    pub note: String,
    #[serde(default)]
    pub reply: Option<String>,
    #[serde(default)]
    pub finding: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
}

/// `POST …/findings/fixed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedRequest {
    pub ids: Vec<String>,
}

/// `POST /scheduler/pause` and `POST /scheduler/resume`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PauseRequest {
    /// The project to pause or resume, by its name. Every project when it
    /// is absent.
    #[serde(default)]
    pub project: Option<String>,
}

/// `POST /scheduler/queue/move`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveRequest {
    pub project: String,
    pub task: String,
    /// The 0-based place in the whole queue; past the end is last.
    pub position: usize,
}

/// The query of a request. Every route reads the parts it has a use for.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RequestQuery {
    /// `GET …/archive`: newest, cost or longest.
    #[serde(default)]
    pub sort: Option<String>,
    /// Where the caller works, an absolute path on the server's machine.
    /// It selects the project when nothing names one.
    #[serde(default)]
    pub directory: Option<PathBuf>,
    /// The project's name, when the route has `-` in its place: a name a
    /// path cannot carry as it is (empty, `.`, `..`, `-`, or with
    /// characters a path gives a meaning to).
    #[serde(default)]
    pub project: Option<String>,
    /// The task's slug, when the route has `-` in its place, for the same
    /// reason.
    #[serde(default)]
    pub task: Option<String>,
    /// `GET …/tasks`: only the tasks whose next move is a human's.
    #[serde(default)]
    pub waiting: bool,
    /// `GET …/questions`: only the questions that wait for a human.
    #[serde(default)]
    pub open: bool,
    /// `GET …/logs`: that log's content instead of the list. `POST
    /// …/attachments`: the name the image was given.
    #[serde(default)]
    pub name: Option<String>,
    /// `GET …/logs`: the log as a stream of its lines, which goes on for
    /// as long as its session runs.
    #[serde(default)]
    pub follow: bool,
    /// `GET …/activity`: only entries strictly older than this RFC 3339
    /// time.
    #[serde(default)]
    pub before: Option<String>,
    /// `GET …/activity`: at most this many entries.
    #[serde(default)]
    pub limit: Option<u32>,
    /// `GET …/archive`: only tasks whose title or description holds it.
    #[serde(default)]
    pub search: Option<String>,
    /// `GET …/archive`: merged, closed or cancelled.
    #[serde(default)]
    pub outcome: Option<String>,
    /// `GET …/archive`: how many tasks to skip.
    #[serde(default)]
    pub offset: Option<u32>,
    /// `GET …/logs?follow=true`: start with only the last N lines.
    #[serde(default)]
    pub tail: Option<usize>,
}
