use std::cell::OnceCell;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::error::CliError;
use super::server_address::{SERVER_VARIABLE, ServerAddress, config_file};
use super::transport::{LogLine, LogLines, SchedulerRequest, TaskEvents, Transport};
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::domain::task::archive_sort::ArchiveSort;
use factory_core::views::activity_view::ActivityView;
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::archive_stats_view::ArchiveStatsView;
use factory_core::views::archive_view::ArchiveView;
use factory_core::views::attachment_view::AttachmentView;
use factory_core::views::comment_view::{CommentListView, CommentView};
use factory_core::views::config_view::ConfigView;
use factory_core::views::finding_view::{FindingListView, FindingView};
use factory_core::views::gate_view::GateView;
use factory_core::views::history_view::HistoryView;
use factory_core::views::init_view::InitView;
use factory_core::views::instructions_view::InstructionsView;
use factory_core::views::log_view::{LogListView, LogView};
use factory_core::views::plan_view::PlanView;
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::project_view::ProjectListView;
use factory_core::views::question_view::{QuestionListView, QuestionView};
use factory_core::views::remove_view::RemoveView;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::{TaskListView, TaskView};
use factory_core::views::timeline_view::TimelineView;
use factory_server::events::Event;
use factory_server::http::dto::{
    AddRequest, AnswerRequest, CancelRequest, CommentOutcomeRequest, EditRequest, FeedbackRequest,
    FixedRequest, InitRequest, PauseRequest, ReportRequest, RouteRequest, VersionView,
};
use factory_server::{API_ROOT, API_VERSION, ELSEWHERE};

/// How long the server has to accept a connection. Its answers have no
/// limit: a gate runs a project's build and tests.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Sends every command and query to the factory server, as one request
/// each. Before the first one it checks that the server speaks its version
/// of the API.
pub struct HttpTransport {
    server: ServerAddress,
    agent: ureq::Agent,
    version_checked: OnceCell<()>,
}

/// The body of a request that has none.
const NO_BODY: Option<&()> = None;

impl HttpTransport {
    pub fn new(server: ServerAddress) -> Self {
        Self {
            server,
            agent: ureq::AgentBuilder::new()
                .timeout_connect(CONNECT_TIMEOUT)
                .build(),
            version_checked: OnceCell::new(),
        }
    }
}

impl Transport for HttpTransport {
    fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, CliError> {
        sendable(&project.directory)?;
        self.check_version()?;
        let on = |task: &str, rest: &str| self.on_task("POST", project, task, rest);
        match command {
            Command::Init => {
                let request = InitRequest {
                    repository: project.directory.clone(),
                };
                self.send::<InitView>(self.request("POST", "/projects"), Some(&request))
            }
            Command::Add {
                description,
                slug,
                auto_build,
            } => self.send::<TaskView>(
                self.on_project("POST", project, "/tasks"),
                Some(&AddRequest {
                    description,
                    slug,
                    auto_build: Some(auto_build),
                }),
            ),
            Command::Plan { task } => self.send::<TaskView>(on(&task, "/plan"), NO_BODY),
            Command::Build { task } => self.send::<TaskView>(on(&task, "/build"), NO_BODY),
            Command::Feedback { task, text } => {
                self.send::<TaskView>(on(&task, "/feedback"), Some(&FeedbackRequest { text }))
            }
            Command::Answer {
                task,
                answers,
                decisions,
                comment,
            } => self.send::<TaskView>(
                on(&task, "/answer"),
                Some(&AnswerRequest {
                    answers,
                    decisions,
                    comment,
                }),
            ),
            Command::Close { task } => self.send::<TaskView>(on(&task, "/close"), NO_BODY),
            Command::Cancel { task, force } => {
                self.send::<TaskView>(on(&task, "/cancel"), Some(&CancelRequest { force }))
            }
            Command::Remove { task } => {
                self.send::<RemoveView>(self.on_task("DELETE", project, &task, ""), NO_BODY)
            }
            Command::Report {
                task,
                outcome,
                reason,
                risk,
            } => self.send::<TaskView>(
                on(&task, "/report"),
                Some(&ReportRequest {
                    outcome,
                    reason,
                    complexity: risk.complexity,
                    complexity_reason: risk.complexity_reason,
                    deploy_steps: risk.deploy_steps,
                    manual_rollback: risk.manual_rollback,
                }),
            ),
            Command::Watch { task } => self.send::<TaskView>(on(&task, "/watch"), NO_BODY),
            Command::Comment {
                task,
                comment,
                outcome,
            } => self.send::<CommentView>(
                on(&task, &format!("/comments/{comment}")),
                Some(&CommentOutcomeRequest {
                    outcome: outcome.outcome,
                    note: outcome.note,
                    reply: outcome.reply,
                    finding: outcome.finding,
                    question: outcome.question,
                }),
            ),
            Command::Route {
                task,
                route,
                reason,
            } => self.send::<TaskView>(on(&task, "/route"), Some(&RouteRequest { route, reason })),
            Command::Approve { task } => self.send::<TaskView>(on(&task, "/approve"), NO_BODY),
            Command::Advance { task } => self.send::<AdvanceView>(on(&task, "/advance"), NO_BODY),
            Command::QuestionAdd { task, question } => {
                self.send::<QuestionView>(on(&task, "/questions"), Some(&question))
            }
            Command::FindingAdd { task, finding } => {
                self.send::<FindingView>(on(&task, "/findings"), Some(&finding))
            }
            Command::FindingFixed { task, ids } => self
                .send::<FindingListView>(on(&task, "/findings/fixed"), Some(&FixedRequest { ids })),
            Command::Edit { task, description } => {
                self.send::<TaskView>(on(&task, "/edit"), Some(&EditRequest { description }))
            }
            // The server titles its tasks by itself: no route asks it to.
            Command::Title { .. } => Err(CliError::new(
                ErrorCode::InvalidInput,
                "only the factory server titles tasks",
            )),
            // The server numbers its tasks by itself at start and on `add`.
            Command::NumberTasks => Err(CliError::new(
                ErrorCode::InvalidInput,
                "only the factory server numbers tasks",
            )),
            // The server backfills usage by itself at start.
            Command::BackfillUsage => Err(CliError::new(
                ErrorCode::InvalidInput,
                "only the factory server backfills usage",
            )),
            Command::Detach { task, name } => {
                let rest = format!("/attachments/{name}");
                self.send::<AttachmentView>(self.on_task("DELETE", project, &task, &rest), NO_BODY)
            }
            Command::Attach {
                task,
                name,
                media_type,
                content,
            } => self.send_image(
                on(&task, "/attachments").query("name", &name),
                &media_type,
                &content,
            ),
        }
    }

    /// A view says only what the server sends. What a query asked for and
    /// only changes how its answer is printed (`--waiting`, `--markdown`)
    /// is put back here.
    fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, CliError> {
        sendable(&project.directory)?;
        self.check_version()?;
        let on = |task: &str, rest: &str| self.on_task("GET", project, task, rest);
        match query {
            Query::Projects => {
                self.send::<ProjectListView>(self.request("GET", "/projects"), NO_BODY)
            }
            Query::Config => {
                self.send::<ConfigView>(self.on_project("GET", project, "/config"), NO_BODY)
            }
            Query::List { waiting } => {
                let request = flag(
                    self.on_project("GET", project, "/tasks"),
                    "waiting",
                    waiting,
                );
                let view: TaskListView = self.call(request, NO_BODY)?;
                Ok(TaskListView {
                    waiting_only: waiting,
                    ..view
                }
                .into())
            }
            Query::ListAll { waiting } => {
                let request = flag(self.request("GET", "/tasks"), "waiting", waiting);
                let request = match &project.project {
                    Some(project) => request.query("project", project),
                    None => request,
                };
                let view: ProjectBoardListView = self.call(request, NO_BODY)?;
                Ok(ProjectBoardListView {
                    waiting_only: waiting,
                    ..view
                }
                .into())
            }
            Query::Status { task } => self.send::<TaskView>(on(&task, ""), NO_BODY),
            Query::History { task } => self.send::<HistoryView>(on(&task, "/history"), NO_BODY),
            Query::Gate { task } => self.send::<GateView>(on(&task, "/gate"), NO_BODY),
            Query::Instructions { task } => {
                self.send::<InstructionsView>(on(&task, "/instructions"), NO_BODY)
            }
            Query::QuestionList { task, open } => {
                self.send::<QuestionListView>(flag(on(&task, "/questions"), "open", open), NO_BODY)
            }
            Query::FindingList { task, markdown } => {
                let view: FindingListView = self.call(on(&task, "/findings"), NO_BODY)?;
                Ok(FindingListView { markdown, ..view }.into())
            }
            Query::Plan { task } => self.send::<PlanView>(on(&task, "/plan"), NO_BODY),
            Query::Timeline { task } => self.send::<TimelineView>(on(&task, "/timeline"), NO_BODY),
            Query::Logs { task } => self.send::<LogListView>(on(&task, "/logs"), NO_BODY),
            Query::Log { task, name } => {
                self.send::<LogView>(on(&task, "/logs").query("name", &name), NO_BODY)
            }
            // No verb follows a log: a log is followed as a stream, on the board.
            Query::FollowedLog { .. } => Err(CliError::new(
                ErrorCode::InvalidInput,
                "the command line follows no log: the board does",
            )),
            // No verb reads an image: agents open its path, people the board.
            Query::Attachment { .. } => Err(CliError::new(
                ErrorCode::InvalidInput,
                "the command line reads no image; open the path `factory status` gives",
            )),
            Query::Comments { task } => {
                self.send::<CommentListView>(on(&task, "/comments"), NO_BODY)
            }
            Query::Activity { before, limit } => {
                let request = self.on_project("GET", project, "/activity");
                let request = match &before {
                    Some(before) => request.query("before", before),
                    None => request,
                };
                let request = match limit {
                    Some(limit) => request.query("limit", &limit.to_string()),
                    None => request,
                };
                self.send::<ActivityView>(request, NO_BODY)
            }
            Query::Archive {
                search,
                outcome,
                sort,
                offset,
                limit,
            } => {
                let request = self.on_project("GET", project, "/archive");
                let sorted = sort
                    .as_deref()
                    .unwrap_or(ArchiveSort::default().as_str())
                    .to_string();
                let request = [("search", search), ("outcome", outcome), ("sort", sort)]
                    .into_iter()
                    .filter_map(|(name, value)| value.map(|value| (name, value)))
                    .chain(offset.map(|offset| ("offset", offset.to_string())))
                    .chain(limit.map(|limit| ("limit", limit.to_string())))
                    .fold(request, |request, (name, value)| {
                        request.query(name, &value)
                    });
                let view: ArchiveView = self.call(request, NO_BODY)?;
                Ok(ArchiveView {
                    offset: offset.unwrap_or(0) as usize,
                    sort: sorted,
                    ..view
                }
                .into())
            }
            Query::ArchiveStats => {
                let request = self.on_project("GET", project, "/archive/stats");
                self.send::<ArchiveStatsView>(request, NO_BODY)
            }
        }
    }

    fn run(&self, project: &ProjectSelector, task: &str) -> Result<TaskView, CliError> {
        sendable(&project.directory)?;
        self.check_version()?;
        self.call(self.on_task("POST", project, task, "/run"), NO_BODY)
    }

    fn scheduler(&self, request: SchedulerRequest) -> Result<SchedulerView, CliError> {
        self.check_version()?;
        let change = |path: &str, project: Option<String>| {
            self.call(self.request("POST", path), Some(&PauseRequest { project }))
        };
        match request {
            SchedulerRequest::Status => self.call(self.request("GET", "/scheduler"), NO_BODY),
            SchedulerRequest::Pause { project } => change("/scheduler/pause", project),
            SchedulerRequest::Resume { project } => change("/scheduler/resume", project),
        }
    }

    /// The server sends each event as a line of data. A stream that ends
    /// or cannot be read gives one last error.
    fn events(&self, project: &ProjectSelector, task: &str) -> Result<TaskEvents, CliError> {
        sendable(&project.directory)?;
        self.check_version()?;
        let request = self.on_task("GET", project, task, "/events");
        let stream = BufReader::new(self.answered(request.call())?.into_reader());
        let closed = self.unreadable("the stream of events ended");
        let events = stream
            .lines()
            .map_while(Result::ok)
            .filter_map(|line| line.strip_prefix("data: ").map(str::to_string))
            .filter_map(|data| serde_json::from_str::<Event>(&data).ok())
            .map(Ok)
            .chain(std::iter::once(Err(closed)));
        Ok(Box::new(events))
    }

    /// The server sends each line of the log as an event of data, and a
    /// last one named `end`. A stream that stops before it gives one last
    /// error.
    fn log_lines(
        &self,
        project: &ProjectSelector,
        task: &str,
        tail: usize,
    ) -> Result<LogLines, CliError> {
        sendable(&project.directory)?;
        self.check_version()?;
        let request = self
            .on_task("GET", project, task, "/logs")
            .query("follow", "true")
            .query("tail", &tail.to_string());
        let stream = BufReader::new(self.answered(request.call())?.into_reader());
        Ok(Box::new(ServerSentLines {
            lines: stream.lines(),
            event: None,
            data: None,
            done: false,
            closed: self.unreadable("the stream of the log ended"),
        }))
    }
}

/// The events of a log's stream, read as the server sends them.
struct ServerSentLines<R: BufRead> {
    lines: std::io::Lines<R>,
    event: Option<String>,
    data: Option<String>,
    done: bool,
    closed: CliError,
}

impl<R: BufRead> Iterator for ServerSentLines<R> {
    type Item = Result<LogLine, CliError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        loop {
            let Some(Ok(line)) = self.lines.next() else {
                self.done = true;
                return Some(Err(self.closed.clone()));
            };
            if let Some(name) = line.strip_prefix("event:") {
                self.event = Some(name.trim().to_string());
            } else if let Some(data) = line.strip_prefix("data:") {
                self.data = Some(data.strip_prefix(' ').unwrap_or(data).to_string());
            } else if line.is_empty() {
                match (self.event.take(), self.data.take()) {
                    (Some(name), _) if name == "end" => {
                        self.done = true;
                        return Some(Ok(LogLine::End));
                    }
                    (_, Some(data)) => return Some(Ok(LogLine::Line(data))),
                    _ => {}
                }
            }
        }
    }
}

impl HttpTransport {
    /// Refuses a server that speaks another version of the API, once. A
    /// factory server that refuses to say its version (it was reached by a
    /// name it does not answer to) is reported in its own words.
    fn check_version(&self) -> Result<(), CliError> {
        if self.version_checked.get().is_some() {
            return Ok(());
        }
        let server = match self.request("GET", "/version").call() {
            Ok(response) => response
                .into_json::<VersionView>()
                .map_err(|_| self.not_a_factory_server())?,
            Err(ureq::Error::Status(_, response)) => {
                return Err(response
                    .into_json::<CliError>()
                    .unwrap_or_else(|_| self.not_a_factory_server()));
            }
            Err(ureq::Error::Transport(_)) => return Err(self.unreachable()),
        };
        if server.api_version != API_VERSION {
            return Err(CliError::new(
                ErrorCode::ApiVersionMismatch,
                format!(
                    "the factory server at {} speaks version {} of the API (factory {}), and \
                     this factory {} speaks version {API_VERSION}; use the same version of \
                     factory on both sides",
                    self.server.url,
                    server.api_version,
                    server.version,
                    env!("CARGO_PKG_VERSION")
                ),
            ));
        }
        let _ = self.version_checked.set(());
        Ok(())
    }

    /// A request to a route of the API.
    fn request(&self, method: &str, path: &str) -> ureq::Request {
        self.agent
            .request(method, &format!("{}{API_ROOT}{path}", self.server.url))
    }

    /// A request about the project: the one named, or else the one of the
    /// directory the command line works in. A name goes in the path only
    /// if a path carries it unchanged; any other goes in the query, with
    /// `-` in its place, so the server gets every name as it was typed.
    /// The directory was checked to be text before any request is built.
    fn on_project(&self, method: &str, project: &ProjectSelector, rest: &str) -> ureq::Request {
        let (place, named) = placed(project.project.as_deref());
        let request = self
            .request(method, &format!("/projects/{place}{rest}"))
            .query("directory", project.directory.to_str().unwrap_or_default());
        match named {
            Some(name) => request.query("project", name),
            None => request,
        }
    }

    /// A request about a task of the project.
    fn on_task(
        &self,
        method: &str,
        project: &ProjectSelector,
        task: &str,
        rest: &str,
    ) -> ureq::Request {
        let (place, named) = placed(Some(task));
        let request = self.on_project(method, project, &format!("/tasks/{place}{rest}"));
        match named {
            Some(task) => request.query("task", task),
            None => request,
        }
    }

    /// Sends a request and takes its answer as the reply of that view.
    fn send<T>(
        &self,
        request: ureq::Request,
        body: Option<&impl Serialize>,
    ) -> Result<Reply, CliError>
    where
        T: DeserializeOwned + Into<Reply>,
    {
        Ok(self.call::<T>(request, body)?.into())
    }

    /// Sends the bytes with their `Content-Type`; the answer is an
    /// `AttachmentView`.
    fn send_image(
        &self,
        request: ureq::Request,
        media_type: &str,
        content: &[u8],
    ) -> Result<Reply, CliError> {
        let answer = request.set("Content-Type", media_type).send_bytes(content);
        let view = self
            .answered(answer)?
            .into_json::<AttachmentView>()
            .map_err(|error| self.unreadable(error))?;
        Ok(view.into())
    }

    /// Sends a request and reads its answer: the view, or the refusal the
    /// server answered with.
    fn call<T: DeserializeOwned>(
        &self,
        request: ureq::Request,
        body: Option<&impl Serialize>,
    ) -> Result<T, CliError> {
        let answer = match body {
            Some(body) => request.send_json(body),
            None => request.call(),
        };
        self.answered(answer)?
            .into_json::<T>()
            .map_err(|error| self.unreadable(error))
    }

    /// The server's answer, or the refusal it answered with.
    fn answered(
        &self,
        answer: Result<ureq::Response, ureq::Error>,
    ) -> Result<ureq::Response, CliError> {
        match answer {
            Ok(response) => Ok(response),
            Err(ureq::Error::Status(status, response)) => Err(response
                .into_json::<CliError>()
                .unwrap_or_else(|_| self.unreadable(format!("status {status}")))),
            Err(ureq::Error::Transport(error)) => Err(CliError::new(
                ErrorCode::Internal,
                format!(
                    "the factory server at {} did not answer the request: {error}",
                    self.server.url
                ),
            )),
        }
    }

    fn unreachable(&self) -> CliError {
        CliError::new(
            ErrorCode::ServerUnreachable,
            format!(
                "no factory server answers at {} ({}); start one there with `factory serve`, or \
                 name another with {SERVER_VARIABLE}=<address> or `server = \"<address>\"` in {}",
                self.server.url,
                self.server.source,
                config_file().display()
            ),
        )
    }

    fn not_a_factory_server(&self) -> CliError {
        CliError::new(
            ErrorCode::Internal,
            format!(
                "{} ({}) answers, but not as a factory server",
                self.server.url, self.server.source
            ),
        )
    }

    fn unreadable(&self, why: impl std::fmt::Display) -> CliError {
        CliError::new(
            ErrorCode::Internal,
            format!(
                "could not read the answer of the factory server at {}: {why}",
                self.server.url
            ),
        )
    }
}

/// Refuses a path that is not UTF-8: a request carries text, and a path
/// sent almost right would be another path on the server.
fn sendable(path: &Path) -> Result<&str, CliError> {
    path.to_str().ok_or_else(|| {
        CliError::new(
            ErrorCode::InvalidInput,
            format!("the path {path:?} is not UTF-8, so it cannot be sent to the factory server"),
        )
    })
}

/// Adds a flag to a request's query, only when it is set.
fn flag(request: ureq::Request, name: &str, set: bool) -> ureq::Request {
    if set {
        request.query(name, "true")
    } else {
        request
    }
}

/// Where a name goes in a request: in the path, or, with `-` in its
/// place there, in the query. No name is `-` in the path and nothing in
/// the query.
fn placed(name: Option<&str>) -> (&str, Option<&str>) {
    match name {
        Some(name) if is_plain(name) => (name, None),
        named => (ELSEWHERE, named),
    }
}

/// Whether a path carries the name unchanged: letters, digits, `-`, `_`
/// and `.` only, and not a name a path gives a meaning to (the empty one,
/// `.`, `..`) or the API does (`-`).
fn is_plain(name: &str) -> bool {
    let reserved = ["", ".", "..", ELSEWHERE].contains(&name);
    let plain = |character: char| character.is_ascii_alphanumeric() || "-_.".contains(character);
    !reserved && name.chars().all(plain)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    use super::*;
    use crate::cli::error::CliErrorCode;
    use crate::cli::in_process_transport::InProcessTransport;
    use crate::cli::server_address::AddressSource;
    use crate::cli::test_support::{
        SLUG, attachment_repository, clock, config_repository, initialise_project, now, ports,
        ready_for_agents, reported_in, slug, some_config, some_task, task_in, task_repository,
        without_playbooks,
    };
    use factory_core::api::Api;
    use factory_core::api::command::{
        CommentOutcomeInput, FindingDecision, FindingInput, QuestionAnswer, QuestionInput,
        RiskInput,
    };
    use factory_core::domain::attachment::attachment::Attachment;
    use factory_core::domain::attachment::attachment_name::AttachmentName;
    use factory_core::domain::attachment::image_bytes::ImageBytes;
    use factory_core::domain::attachment::media_type::MediaType;
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::review_comment::comment_author::CommentAuthor;
    use factory_core::domain::review_comment::comment_id::CommentId;
    use factory_core::domain::review_comment::review_comment::ReviewComment;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::repositories::file_attachment_repository::AttachmentRepository;
    use factory_core::infrastructure::repositories::file_comment_repository::{
        CommentRepository, FileCommentRepository,
    };
    use factory_core::infrastructure::repositories::toml_config_repository::{
        ConfigRepository, TomlConfigRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::project_board_view::ProjectBoardView;
    use factory_core::wiring::{Ports, TestWiring};
    use factory_server::server::RunningServer;

    #[test]
    fn it_should_fail_if_no_server_answers() {
        let nobody = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let transport = HttpTransport::new(ServerAddress::new(
            &nobody.to_string(),
            AddressSource::Variable,
        ));

        let response = transport.query(&ProjectSelector::directory("/code"), Query::Projects);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::ServerUnreachable,
                format!(
                    "no factory server answers at http://{nobody} (from FACTORY_SERVER); start \
                     one there with `factory serve`, or name another with \
                     FACTORY_SERVER=<address> or `server = \"<address>\"` in {}",
                    config_file().display()
                )
            ))
        );
    }

    #[cfg(unix)]
    #[test]
    fn it_should_fail_if_the_directory_is_not_text() {
        use std::os::unix::ffi::OsStrExt;
        let directory = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xffx"));
        let nobody = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let transport = HttpTransport::new(ServerAddress::new(
            &nobody.to_string(),
            AddressSource::Variable,
        ));
        let refusal = CliError::new(
            ErrorCode::InvalidInput,
            "the path \"/tmp/\\xFFx\" is not UTF-8, so it cannot be sent to the factory server",
        );

        let command = transport.execute(&ProjectSelector::directory(directory), Command::Init);
        let query = transport.query(
            &ProjectSelector::directory(directory).named("todo-cli"),
            Query::List { waiting: false },
        );

        assert_eq!((command, query), (Err(refusal.clone()), Err(refusal)));
    }

    #[test]
    fn it_should_fail_if_the_server_speaks_another_api_version() {
        let server = answering(r#"{"version":"9.9.9","api_version":2}"#);
        let transport = HttpTransport::new(ServerAddress::new(&server, AddressSource::Default));

        let response = transport.query(&ProjectSelector::directory("/code"), Query::Projects);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::ApiVersionMismatch,
                format!(
                    "the factory server at http://{server} speaks version 2 of the API (factory \
                     9.9.9), and this factory {} speaks version 1; use the same version of \
                     factory on both sides",
                    env!("CARGO_PKG_VERSION")
                )
            ))
        );
    }

    #[test]
    fn it_should_fail_if_what_answers_is_not_a_factory_server() {
        let server = answering(r#"{"hello":"world"}"#);
        let transport = HttpTransport::new(ServerAddress::new(&server, AddressSource::Default));

        let response = transport.query(&ProjectSelector::directory("/code"), Query::Projects);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Internal,
                format!(
                    "http://{server} (the default address) answers, but not as a factory server"
                )
            ))
        );
    }

    #[test]
    fn it_should_fail_with_the_server_s_refusal_if_it_refuses_to_say_its_version() {
        let server = answering_with(
            "403 Forbidden",
            r#"{"error":"this server does not answer to the name 'lab'","code":"host-not-allowed"}"#,
        );
        let transport = HttpTransport::new(ServerAddress::new(&server, AddressSource::Default));

        let response = transport.query(&ProjectSelector::directory("/code"), Query::Projects);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::HostNotAllowed,
                "this server does not answer to the name 'lab'"
            ))
        );
    }

    #[test]
    fn it_should_fail_if_what_refuses_is_not_a_factory_server() {
        let server = answering_with("404 Not Found", "<html>Not found</html>");
        let transport = HttpTransport::new(ServerAddress::new(&server, AddressSource::Default));

        let response = transport.query(&ProjectSelector::directory("/code"), Query::Projects);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Internal,
                format!(
                    "http://{server} (the default address) answers, but not as a factory server"
                )
            ))
        );
    }

    #[test]
    fn it_should_read_a_followed_log_until_its_end() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[task_in(Phase::Building)]);
        let logs = dir.paths().agent_logs_dir(&slug());
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(
            logs.join("20260102T000000Z-building.jsonl"),
            "one\ntwo\nthree\n",
        )
        .unwrap();
        let server = serve(api(&dir));

        let lines = transport(&server)
            .log_lines(&here(&dir), SLUG, 2)
            .unwrap()
            .collect::<Vec<_>>();

        assert_eq!(
            lines,
            vec![
                Ok(LogLine::Line("two".to_string())),
                Ok(LogLine::Line("three".to_string())),
                Ok(LogLine::End),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_follow_a_task_with_no_log() {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        task_repository(&dir, &[task_in(Phase::Building)]);
        let server = serve(api(&dir));

        let followed = transport(&server)
            .log_lines(&here(&dir), SLUG, 20)
            .map(|_| ());

        assert_eq!(
            followed.map_err(|error| error.code),
            Err(CliErrorCode::Known(ErrorCode::LogNotFound))
        );
    }

    #[test]
    fn it_should_initialise_the_repository_of_the_directory_through_a_server() {
        let dir = TestFactoryDir::new();
        let configs = TomlConfigRepository::new(dir.paths());
        let server = serve(api(&dir));

        let response = transport(&server).execute(&here(&dir), Command::Init);

        assert_eq!(
            response,
            Ok(Reply::Init(InitView {
                created: true,
                base_branch: "main".to_string(),
                config_file: dir.paths().config_file().display().to_string(),
                readiness: without_playbooks(),
            }))
        );
        assert_eq!(
            configs.find().unwrap(),
            Some(FactoryConfig::initial(dir.paths().root()))
        );
    }

    #[test]
    fn it_should_send_detach_as_a_delete_of_the_attachment() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(&dir, &[some_task()]);
        attachment_repository(&dir)
            .insert(
                &slug(),
                &Attachment {
                    name: AttachmentName::numbered(1, "a.png", MediaType::Png),
                    bytes: 3,
                },
                &ImageBytes::new(vec![1, 2, 3]).unwrap(),
            )
            .unwrap();
        let server = serve(api(&dir));
        let attached = dir.paths().attachments_dir(&slug()).join("01-a.png");

        let response = transport(&server).execute(
            &here(&dir),
            Command::Detach {
                task: SLUG.to_string(),
                name: "01-a.png".to_string(),
            },
        );

        assert_eq!(
            response,
            Ok(Reply::Attachment(AttachmentView {
                name: "01-a.png".to_string(),
                media_type: "image/png".to_string(),
                bytes: 3,
                path: attached.display().to_string(),
            }))
        );
        assert!(!attached.exists());
    }

    #[test]
    fn it_should_attach_an_image_through_a_server() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(&dir, &[some_task()]);
        let server = serve(api(&dir));
        let attached = dir.paths().attachments_dir(&slug()).join("01-bug.png");

        let response = transport(&server).execute(
            &here(&dir),
            Command::Attach {
                task: SLUG.to_string(),
                name: "bug.png".to_string(),
                media_type: "image/png".to_string(),
                content: vec![1, 2, 3],
            },
        );

        assert_eq!(
            response,
            Ok(Reply::Attachment(AttachmentView {
                name: "01-bug.png".to_string(),
                media_type: "image/png".to_string(),
                bytes: 3,
                path: attached.display().to_string(),
            }))
        );
        assert_eq!(std::fs::read(attached).unwrap(), vec![1, 2, 3]);
    }

    /// The same commands on two factories that start alike, one through a
    /// server and one in this process, answer alike, but for the server's
    /// own field: the task an add or an edit leaves untitled is pending its
    /// title.
    #[test]
    fn it_should_answer_every_command_as_the_api_does() {
        let served = seeded();
        let local = seeded();
        let server = serve(api(&served));
        let transport = transport(&server);
        let api = api(&local);

        let over_http: Vec<Result<Reply, CliError>> = commands()
            .into_iter()
            .map(|command| transport.execute(&here(&served), command))
            .collect();
        let in_process: Vec<Result<Reply, CliError>> = commands()
            .into_iter()
            .map(|command| api.execute(&here(&local), command).map_err(CliError::from))
            .collect();

        assert_eq!(over_http, title_pending_at(in_process, &[0, 1]));
        assert_eq!(
            refusals(&over_http),
            vec![
                (15, CliErrorCode::Known(ErrorCode::Internal)),
                (16, CliErrorCode::Known(ErrorCode::PullRequestNotMerged))
            ]
        );
    }

    /// Every query on one factory, through a server and in this process,
    /// answers alike.
    #[test]
    fn it_should_answer_every_query_as_the_api_does() {
        let dir = seeded();
        initialise_project(
            &dir.home(),
            "repository",
            &dir.paths().root().display().to_string(),
        );
        // A project that is not ready gives the views of the server a
        // problem the API does not know of.
        ready_for_agents(&dir);
        let logs = dir.paths().agent_logs_dir(&slug_of("d-verifying"));
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(logs.join("20260101T000000Z-verification.jsonl"), "{}\n").unwrap();
        let api = api(&dir);
        let server = serve(api.clone());
        let transport = transport(&server);
        let named = here(&dir).named("repository");

        let over_http: Vec<Result<Reply, CliError>> = queries()
            .into_iter()
            .flat_map(|query| {
                [
                    transport.query(&here(&dir), query.clone()),
                    transport.query(&named, query),
                ]
            })
            .collect();
        let in_process: Vec<Result<Reply, CliError>> = queries()
            .into_iter()
            .flat_map(|query| {
                [
                    api.query(&here(&dir), query.clone())
                        .map_err(CliError::from),
                    api.query(&named, query).map_err(CliError::from),
                ]
            })
            .collect();

        assert_eq!(without_title_pending(over_http.clone()), in_process);
        assert_eq!(
            refusals(&over_http),
            vec![
                (9, CliErrorCode::Known(ErrorCode::InvalidInput)),
                (11, CliErrorCode::Known(ErrorCode::InvalidInput)),
                (32, CliErrorCode::Known(ErrorCode::LogNotFound)),
                (33, CliErrorCode::Known(ErrorCode::LogNotFound)),
                (34, CliErrorCode::Known(ErrorCode::InvalidInput)),
                (35, CliErrorCode::Known(ErrorCode::InvalidInput)),
            ]
        );
    }

    /// A name no path carries unchanged reaches the server as it was
    /// typed: the answer is the API's own, whatever the verb.
    #[test]
    fn it_should_answer_as_the_api_does_for_a_task_no_path_can_name() {
        let dir = seeded();
        let api = api(&dir);
        let server = serve(api.clone());
        let transport = transport(&server);
        let asked = || {
            UNUSUAL_NAMES.iter().flat_map(|name| {
                let commands = commands_on(name).into_iter().map(Asked::Command);
                commands.chain(queries_on(name).into_iter().map(Asked::Query))
            })
        };

        let over_http: Vec<Result<Reply, CliError>> = asked()
            .map(|asked| asked.through(&transport, &here(&dir)))
            .collect();
        let in_process: Vec<Result<Reply, CliError>> = asked()
            .map(|asked| asked.through(&InProcessTransport::new(api.clone()), &here(&dir)))
            .collect();

        assert_eq!(over_http, in_process);
        assert_eq!(
            codes(&over_http),
            vec![CliErrorCode::Known(ErrorCode::InvalidInput)]
        );
    }

    #[test]
    fn it_should_answer_as_the_api_does_for_a_project_no_path_can_name() {
        let dir = seeded();
        let api = api(&dir);
        let server = serve(api.clone());
        let transport = transport(&server);
        let here = here(&dir);
        let asked = || {
            UNUSUAL_NAMES.iter().flat_map(|name| {
                let project = here.clone().named(*name);
                let add = Command::Add {
                    description: "Add due dates".to_string(),
                    slug: None,
                    auto_build: false,
                };
                let commands = commands_on("a-backlog").into_iter().chain([add]);
                let about_project = [Query::Config, Query::List { waiting: false }];
                let queries = queries_on("a-backlog").into_iter().chain(about_project);
                commands
                    .map(Asked::Command)
                    .chain(queries.map(Asked::Query))
                    .map(move |asked| (project.clone(), asked))
            })
        };

        let over_http: Vec<Result<Reply, CliError>> = asked()
            .map(|(project, asked)| asked.through(&transport, &project))
            .collect();
        let in_process: Vec<Result<Reply, CliError>> = asked()
            .map(|(project, asked)| asked.through(&InProcessTransport::new(api.clone()), &project))
            .collect();

        assert_eq!(over_http, in_process);
        assert_eq!(
            codes(&over_http),
            vec![CliErrorCode::Known(ErrorCode::ProjectNotFound)]
        );
    }

    #[test]
    fn it_should_fail_to_find_a_project_named_like_no_project() {
        let dir = seeded();
        let server = serve(api(&dir));

        let response =
            transport(&server).query(&here(&dir).named("-"), Query::List { waiting: false });

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::ProjectNotFound,
                "project '-' not found; `factory projects` lists the projects the factory is set up for"
            ))
        );
    }

    /// Names a path would change or read as something else.
    const UNUSUAL_NAMES: [&str; 9] = [
        "",
        ".",
        "..",
        "-",
        "%2e",
        "%2e%2e",
        "a/b",
        "../tasks",
        "a b?c#d&task=x",
    ];

    enum Asked {
        Command(Command),
        Query(Query),
    }

    impl Asked {
        fn through(
            self,
            transport: &dyn Transport,
            project: &ProjectSelector,
        ) -> Result<Reply, CliError> {
            match self {
                Self::Command(command) => transport.execute(project, command),
                Self::Query(query) => transport.query(project, query),
            }
        }
    }

    /// Every command that acts on a task, on that one.
    fn commands_on(task: &str) -> Vec<Command> {
        let task = || task.to_string();
        vec![
            Command::Edit {
                task: task(),
                description: "Add due dates and an overdue filter".to_string(),
            },
            Command::Plan { task: task() },
            Command::Build { task: task() },
            Command::Feedback {
                task: task(),
                text: "split the migration out".to_string(),
            },
            Command::Answer {
                task: task(),
                answers: vec![],
                decisions: vec![],
                comment: Some("keep it small".to_string()),
            },
            Command::Close { task: task() },
            Command::Cancel {
                task: task(),
                force: false,
            },
            Command::Remove { task: task() },
            Command::Report {
                task: task(),
                outcome: "done".to_string(),
                reason: None,
                risk: RiskInput::default(),
            },
            Command::Advance { task: task() },
            Command::QuestionAdd {
                task: task(),
                question: QuestionInput {
                    question: "Which format?".to_string(),
                    context: None,
                    options: vec![],
                    recommendation: "ISO".to_string(),
                },
            },
            Command::FindingAdd {
                task: task(),
                finding: FindingInput {
                    severity: "high".to_string(),
                    category: "correctness".to_string(),
                    location: "src/todo.rs:42".to_string(),
                    summary: "Dates are parsed twice".to_string(),
                    status: "fixed".to_string(),
                    risk: None,
                    recommendation: None,
                },
            },
            Command::FindingFixed {
                task: task(),
                ids: vec!["F1".to_string()],
            },
            Command::Attach {
                task: task(),
                name: "bug.png".to_string(),
                media_type: "image/png".to_string(),
                content: vec![1, 2, 3],
            },
        ]
    }

    /// Every query about a task, about that one.
    fn queries_on(task: &str) -> Vec<Query> {
        let task = || task.to_string();
        vec![
            Query::Status { task: task() },
            Query::History { task: task() },
            Query::Gate { task: task() },
            Query::Instructions { task: task() },
            Query::QuestionList {
                task: task(),
                open: false,
            },
            Query::FindingList {
                task: task(),
                markdown: false,
            },
            Query::Plan { task: task() },
            Query::Timeline { task: task() },
            Query::Logs { task: task() },
            Query::Log {
                task: task(),
                name: "a.jsonl".to_string(),
            },
        ]
    }

    /// The codes of the refusals among the answers, each once, in order.
    /// Fails if an answer is no refusal.
    fn codes(answers: &[Result<Reply, CliError>]) -> Vec<CliErrorCode> {
        answers
            .iter()
            .map(|answer| answer.as_ref().unwrap_err().code.clone())
            .fold(Vec::new(), |mut codes, code| {
                if !codes.contains(&code) {
                    codes.push(code);
                }
                codes
            })
    }

    /// A factory with a task in each phase the commands below need.
    fn seeded() -> TestFactoryDir {
        let dir = TestFactoryDir::new();
        ready_for_agents(&dir);
        let blocked = Task {
            blocked: Some("1 finding needs a decision".to_string()),
            ..named("d-verifying", task_in(Phase::Verification))
        };
        task_repository(
            &dir,
            &[
                named("a-backlog", some_task()),
                named("b-planning", task_in(Phase::Planning)),
                named("c-ready", task_in(Phase::ReadyToBuild)),
                named("c-approved", task_in(Phase::ReadyToBuild)),
                blocked,
                named("e-published", task_in(Phase::Review)),
                named("f-cancelled", task_in(Phase::Cancelled)),
                named(
                    "g-planned",
                    reported_in(Phase::Planning, Outcome::Done, None),
                ),
                named("h-publishing", task_in(Phase::Publishing)),
                Task {
                    revise_rounds: 1,
                    ..named("i-revising", task_in(Phase::Revise))
                },
            ],
        );
        let handed = ReviewComment {
            id: CommentId::new("r12").unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: Some("src/todo.rs".to_string()),
            line: Some(42),
            body: "rename this".to_string(),
            created_at: now(),
            from_factory: false,
            round: Some(1),
            outcome: None,
        };
        FileCommentRepository::new(dir.paths())
            .insert(&slug_of("i-revising"), &handed)
            .unwrap();
        dir
    }

    /// The replies with no task pending its title: the server titles the
    /// untitled tasks when it starts, so whether one is pending when it is
    /// asked depends on when.
    fn without_title_pending(
        replies: Vec<Result<Reply, CliError>>,
    ) -> Vec<Result<Reply, CliError>> {
        let settled = |task: TaskView| TaskView {
            title_pending: false,
            auto_build: false,
            ..task
        };
        replies
            .into_iter()
            .map(|reply| match reply {
                Ok(Reply::Task(task)) => Ok(Reply::Task(settled(task))),
                Ok(Reply::Tasks(list)) => Ok(Reply::Tasks(TaskListView {
                    tasks: list.tasks.into_iter().map(settled).collect(),
                    ..list
                })),
                Ok(Reply::Board(board)) => Ok(Reply::Board(ProjectBoardListView {
                    projects: (board.projects.into_iter())
                        .map(|project| ProjectBoardView {
                            tasks: project.tasks.into_iter().map(settled).collect(),
                            ..project
                        })
                        .collect(),
                    ..board
                })),
                other => other,
            })
            .collect()
    }

    /// The replies, those at `indices` with their task pending its title.
    fn title_pending_at(
        replies: Vec<Result<Reply, CliError>>,
        indices: &[usize],
    ) -> Vec<Result<Reply, CliError>> {
        replies
            .into_iter()
            .enumerate()
            .map(|(index, reply)| match reply {
                Ok(Reply::Task(task)) if indices.contains(&index) => Ok(Reply::Task(TaskView {
                    title_pending: true,
                    auto_build: false,
                    ..task
                })),
                other => other,
            })
            .collect()
    }

    /// Every command, in an order each one is legal in, but `close`: no
    /// pull request is merged.
    fn commands() -> Vec<Command> {
        let task = |slug: &str| slug.to_string();
        vec![
            Command::Add {
                description: "Add due dates".to_string(),
                slug: None,
                auto_build: false,
            },
            Command::Edit {
                task: task("a-backlog"),
                description: "Add due dates and an overdue filter".to_string(),
            },
            Command::Plan {
                task: task("a-backlog"),
            },
            Command::QuestionAdd {
                task: task("b-planning"),
                question: QuestionInput {
                    question: "Which format?".to_string(),
                    context: Some("It is printed.".to_string()),
                    options: vec!["ISO".to_string(), "local".to_string()],
                    recommendation: "a".to_string(),
                },
            },
            Command::Report {
                task: task("b-planning"),
                outcome: "needs-human".to_string(),
                reason: Some("1 question".to_string()),
                risk: RiskInput::default(),
            },
            Command::Advance {
                task: task("g-planned"),
            },
            Command::Answer {
                task: task("b-planning"),
                answers: vec![QuestionAnswer {
                    question: "Q1".to_string(),
                    answer: "b".to_string(),
                }],
                decisions: vec![],
                comment: Some("keep it small".to_string()),
            },
            Command::Feedback {
                task: task("c-ready"),
                text: "split the migration out".to_string(),
            },
            Command::Build {
                task: task("c-approved"),
            },
            Command::FindingAdd {
                task: task("d-verifying"),
                finding: FindingInput {
                    severity: "high".to_string(),
                    category: "correctness".to_string(),
                    location: "src/todo.rs:42".to_string(),
                    summary: "Dates are parsed twice".to_string(),
                    status: "needs-decision".to_string(),
                    risk: Some("a wrong date".to_string()),
                    recommendation: Some("fix".to_string()),
                },
            },
            Command::Answer {
                task: task("d-verifying"),
                answers: vec![],
                decisions: vec![FindingDecision {
                    finding: "F1".to_string(),
                    decision: "fix".to_string(),
                }],
                comment: None,
            },
            Command::FindingFixed {
                task: task("d-verifying"),
                ids: vec!["F1".to_string()],
            },
            Command::Report {
                task: task("h-publishing"),
                outcome: "done".to_string(),
                reason: None,
                risk: RiskInput {
                    complexity: Some("low".to_string()),
                    complexity_reason: Some("a one-line fix".to_string()),
                    deploy_steps: false,
                    manual_rollback: false,
                },
            },
            Command::Comment {
                task: task("i-revising"),
                comment: "r12".to_string(),
                outcome: CommentOutcomeInput {
                    outcome: "done".to_string(),
                    note: "renamed".to_string(),
                    reply: None,
                    finding: None,
                    question: None,
                },
            },
            Command::Route {
                task: task("e-published"),
                route: "human".to_string(),
                reason: Some("touches billing".to_string()),
            },
            Command::Approve {
                task: task("e-published"),
            },
            Command::Close {
                task: task("e-published"),
            },
            Command::Cancel {
                task: task("e-published"),
                force: true,
            },
            Command::Remove {
                task: task("f-cancelled"),
            },
        ]
    }

    /// Every query. `--all` refuses a named project, no log has that name
    /// and the last task is no slug.
    fn queries() -> Vec<Query> {
        let task = || "d-verifying".to_string();
        vec![
            Query::Projects,
            Query::Config,
            Query::List { waiting: false },
            Query::List { waiting: true },
            Query::ListAll { waiting: false },
            Query::ListAll { waiting: true },
            Query::Status { task: task() },
            Query::History { task: task() },
            Query::Gate { task: task() },
            Query::Instructions { task: task() },
            Query::QuestionList {
                task: task(),
                open: true,
            },
            Query::FindingList {
                task: task(),
                markdown: true,
            },
            Query::Plan { task: task() },
            Query::Timeline { task: task() },
            Query::Logs { task: task() },
            Query::Log {
                task: task(),
                name: "20260101T000000Z-verification.jsonl".to_string(),
            },
            Query::Log {
                task: task(),
                name: "another.jsonl".to_string(),
            },
            Query::Status {
                task: "Not A Slug".to_string(),
            },
            Query::Comments {
                task: "i-revising".to_string(),
            },
            Query::Archive {
                search: Some("task".to_string()),
                outcome: Some("cancelled".to_string()),
                sort: Some("cost".to_string()),
                offset: Some(1),
                limit: Some(1),
            },
            Query::ArchiveStats,
        ]
    }

    /// Which answers were refusals, with their codes.
    fn refusals(answers: &[Result<Reply, CliError>]) -> Vec<(usize, CliErrorCode)> {
        answers
            .iter()
            .enumerate()
            .filter_map(|(index, answer)| {
                answer
                    .as_ref()
                    .err()
                    .map(|error| (index, error.code.clone()))
            })
            .collect()
    }

    fn named(slug: &str, task: Task) -> Task {
        Task {
            slug: slug_of(slug),
            ..task
        }
    }

    fn slug_of(slug: &str) -> TaskSlug {
        TaskSlug::new(slug).unwrap()
    }

    fn api(dir: &TestFactoryDir) -> Api {
        Api::over(Arc::new(TestWiring::new(
            dir.home(),
            dir.paths().root(),
            Ports {
                clock: clock(),
                ..ports(dir)
            },
        )))
    }

    fn here(dir: &TestFactoryDir) -> ProjectSelector {
        ProjectSelector::directory(dir.paths().root())
    }

    /// The factory server on a free port of this machine, until the test
    /// ends.
    fn serve(api: Api) -> RunningServer {
        crate::cli::test_support::serve(api, 0)
    }

    fn transport(server: &RunningServer) -> HttpTransport {
        HttpTransport::new(ServerAddress::new(
            &server.addresses()[0].to_string(),
            AddressSource::Variable,
        ))
    }

    /// Something that answers one request with `body`, as JSON, and says
    /// where it listens.
    fn answering(body: &'static str) -> String {
        answering_with("200 OK", body)
    }

    /// The same, with the status it answers with.
    fn answering_with(status: &'static str, body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            BufReader::new(stream.try_clone().unwrap())
                .lines()
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
                .for_each(drop);
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        address
    }
}
