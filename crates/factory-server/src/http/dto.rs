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
    /// Absent or null is false.
    #[serde(default)]
    pub auto_build: Option<bool>,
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

/// The query of a route about a project: `directory` is where the caller
/// works, an absolute path on the server's machine, which selects the
/// project when nothing names one; `project` is the project's name when the
/// route has `-` in its place, for a name a path cannot carry as it is
/// (empty, `.`, `..`, `-`, or with characters a path gives a meaning to).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ProjectQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
}

/// The query of a route about one task: the project's, and `task`, the
/// task's slug when the route has `-` in its place, for the same reason.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
}

/// `GET /tasks`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BoardQuery {
    /// Only the project of this name.
    #[serde(default)]
    pub project: Option<String>,
    /// Only the tasks whose next move is a human's.
    #[serde(default)]
    pub waiting: bool,
}

/// `GET /projects/{p}/tasks`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskListQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    /// Only the tasks whose next move is a human's.
    #[serde(default)]
    pub waiting: bool,
}

/// `GET /projects/{p}/activity`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ActivityQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    /// Only entries strictly older than this RFC 3339 time.
    #[serde(default)]
    pub before: Option<String>,
    /// At most this many entries.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `GET /projects/{p}/archive`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ArchiveQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    /// Only tasks whose title or description holds it.
    #[serde(default)]
    pub search: Option<String>,
    /// Merged, closed or cancelled.
    #[serde(default)]
    pub outcome: Option<String>,
    /// Newest, cost or longest.
    #[serde(default)]
    pub sort: Option<String>,
    /// How many tasks to skip.
    #[serde(default)]
    pub offset: Option<u32>,
    /// At most this many tasks.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `GET …/questions`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct QuestionListQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    /// Only the questions that wait for a human.
    #[serde(default)]
    pub open: bool,
}

/// `GET …/logs`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LogsQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    /// That log's content instead of the list.
    #[serde(default)]
    pub name: Option<String>,
    /// The log as a stream of its lines, which goes on for as long as its
    /// session runs.
    #[serde(default)]
    pub follow: bool,
    /// With `follow`: start with only the last N lines.
    #[serde(default)]
    pub tail: Option<usize>,
}

/// `POST …/attachments`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AttachQuery {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    /// The name the image is given.
    #[serde(default)]
    pub name: Option<String>,
}
