use axum::Json;
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderName};
use axum::response::{IntoResponse, Response};
use factory_core::api::command::{
    Command, CommentOutcomeInput, FindingInput, QuestionInput, RiskInput,
};
use factory_core::api::error::{ApiError, LOG_NOT_FOUND};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::attachment_view::AttachmentContentView;
use factory_core::views::log_view::{LogListView, LogView};
use factory_core::views::task_view::TaskView;

use super::blocking::run_blocking;
use super::dto::{
    AddRequest, AnswerRequest, CancelRequest, CommentOutcomeRequest, EditRequest, FeedbackRequest,
    FixedRequest, ReportRequest, RequestQuery, RouteRequest,
};
use super::error::HttpError;
use super::extract::{Body, Params, RawBody, Segments, parse};
use super::log_stream::{self, LogLines, LogSource};
use super::{selector, task_named};
use crate::factory::Factory;
use crate::scheduler::{Scheduler, TaskKey};

/// The name of an image sent without one.
const UNNAMED_IMAGE: &str = "image";

type Answer = Result<Json<Reply>, HttpError>;
type OnTask = Segments<(String, String)>;

/// What `GET …/logs` answers with: a view, or a log as a stream.
pub enum LogsAnswer {
    View(Box<Json<Reply>>),
    Lines(LogLines),
}

impl IntoResponse for LogsAnswer {
    fn into_response(self) -> Response {
        match self {
            Self::View(view) => view.into_response(),
            Self::Lines(lines) => lines.into_response(),
        }
    }
}

/// `GET /projects/{p}/tasks`, each task with the problem the scheduler
/// recorded for it.
pub async fn list(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let query = Query::List {
        waiting: query.waiting,
    };
    ask_with_server_fields(factory, scheduler, project, query).await
}

/// `POST /projects/{p}/tasks`.
pub async fn add(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
    Body(request): Body<AddRequest>,
) -> Answer {
    let project = selector(project, &query)?;
    let command = Command::Add {
        description: request.description,
        slug: request.slug,
    };
    change(factory, project, command).await
}

/// `GET /projects/{p}/tasks/{t}`, with the problem the scheduler recorded
/// for the task.
pub async fn status(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask_with_server_fields(factory, scheduler, project, Query::Status { task }).await
}

/// `DELETE /projects/{p}/tasks/{t}`.
pub async fn remove(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::Remove { task }).await
}

/// `GET …/history`.
pub async fn history(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::History { task }).await
}

/// `GET …/timeline`.
pub async fn timeline(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Timeline { task }).await
}

/// `GET …/gate`. A gate that fails is still an answer: its view says so.
pub async fn gate(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Gate { task }).await
}

/// `GET …/instructions`.
pub async fn instructions(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Instructions { task }).await
}

/// `GET …/plan`: the files under the task's plan path.
pub async fn plan(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Plan { task }).await
}

/// `POST …/plan`: the verb `plan`, which shares its route with the plan's
/// files.
pub async fn start_planning(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::Plan { task }).await
}

/// `GET …/logs`: the task's session logs, or with `name` one log's content.
/// With `follow`, a log as a stream of its lines, which goes on while its
/// session runs: the log named, or else the one of the session at work,
/// or else the newest.
pub async fn logs(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Result<LogsAnswer, HttpError> {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    if query.follow {
        let running = scheduler.clone();
        let source =
            run_blocking(move || followed(&factory, &running, &project, task, query.name)).await?;
        return Ok(LogsAnswer::Lines(log_stream::lines(
            scheduler, source, query.tail,
        )));
    }
    let query = match query.name {
        Some(name) => Query::Log { task, name },
        None => Query::Logs { task },
    };
    let view = ask(factory, project, query).await?;
    Ok(LogsAnswer::View(Box::new(view)))
}

/// `POST …/run`: starts the task's agent now, ahead of the queue. Answers
/// with the task once its run holds it. The verb takes nothing, but a body
/// a client sent with it is read: one left unread would cost the client
/// its connection.
pub async fn run(
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    RawBody(_): RawBody,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    run_blocking(move || scheduler.run(&project, task))
        .await
        .map(Json)
}

/// `POST …/cancel`: stops the agent at work on the task, if the scheduler
/// runs one, then cancels it. No run starts for the task until the cancel
/// answers; a refused cancel that stopped an agent leaves the task a
/// problem, so it is not started again at once.
pub async fn cancel(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    RawBody(body): RawBody,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let request: CancelRequest = parse(&body)?;
    run_blocking(move || {
        let key = TaskKey {
            project: factory.project_name(&project)?,
            task: task.clone(),
        };
        let halt = scheduler.halt(&key);
        let command = Command::Cancel {
            task,
            force: request.force,
        };
        factory
            .execute(&project, command)
            .inspect_err(|error| halt.refused(error))
    })
    .await
    .map(Json)
}

/// `GET …/questions`.
pub async fn questions(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let query = Query::QuestionList {
        task,
        open: query.open,
    };
    ask(factory, project, query).await
}

/// `POST …/questions`.
pub async fn ask_question(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    Body(question): Body<QuestionInput>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::QuestionAdd { task, question }).await
}

/// `GET …/findings`.
pub async fn findings(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let query = Query::FindingList {
        task,
        markdown: false,
    };
    ask(factory, project, query).await
}

/// `POST …/findings`.
pub async fn record_finding(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    Body(finding): Body<FindingInput>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::FindingAdd { task, finding }).await
}

/// `POST …/findings/fixed`.
pub async fn fix_findings(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    Body(request): Body<FixedRequest>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let command = Command::FindingFixed {
        task,
        ids: request.ids,
    };
    change(factory, project, command).await
}

/// `GET …/comments`.
pub async fn comments(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Comments { task }).await
}

/// `POST …/comments/{comment}`.
pub async fn record_comment(
    State(factory): State<Factory>,
    Segments((project, task, comment)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
    Body(request): Body<CommentOutcomeRequest>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let command = Command::Comment {
        task,
        comment,
        outcome: CommentOutcomeInput {
            outcome: request.outcome,
            note: request.note,
            reply: request.reply,
            finding: request.finding,
            question: request.question,
        },
    };
    change(factory, project, command).await
}

/// `POST …/{verb}`: build, feedback, answer, edit, close, report or advance
/// (`run` and `cancel` have routes of their own). An `advance` that leaves the task where it was is still an
/// answer: its view says so.
pub async fn act(
    State(factory): State<Factory>,
    Segments((project, task, verb)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
    RawBody(body): RawBody,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let command = command(&verb, task, &body)?;
    change(factory, project, command).await
}

/// `POST …/attachments?name=`: the body is the image, `Content-Type` its
/// media type; no name is `image`.
pub async fn attach(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    headers: HeaderMap,
    RawBody(body): RawBody,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let media_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let command = Command::Attach {
        task,
        name: query.name.unwrap_or_else(|| UNNAMED_IMAGE.to_string()),
        media_type,
        content: body.to_vec(),
    };
    change(factory, project, command).await
}

/// `DELETE …/attachments/{name}`.
pub async fn detach(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::Detach { task, name }).await
}

/// `GET …/attachments/{name}`: the image's bytes, with its media type.
pub async fn attachment(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
) -> Result<([(HeaderName, String); 1], Vec<u8>), HttpError> {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let image: AttachmentContentView = run_blocking(move || {
        factory
            .query(&project, Query::Attachment { task, name })?
            .try_into()
    })
    .await?;
    Ok(([(CONTENT_TYPE, image.media_type)], image.content))
}

/// Which log to follow, and whether a session is still writing it. Only a
/// log the task lists is followed.
fn followed(
    factory: &Factory,
    scheduler: &Scheduler,
    project: &ProjectSelector,
    task: String,
    name: Option<String>,
) -> Result<LogSource, ApiError> {
    let running = TaskKey {
        project: factory.project_name(project)?,
        task: task.clone(),
    };
    let logs: LogListView = factory
        .query(project, Query::Logs { task: task.clone() })?
        .try_into()?;
    let live = scheduler.session_log(&running);
    let live_name = live
        .as_ref()
        .and_then(|log| log.file_name())
        .map(|name| name.to_string_lossy().into_owned());
    let newest = logs.logs.last().map(|log| log.name.clone());
    let name = name
        .or_else(|| live_name.clone())
        .or(newest)
        .ok_or_else(|| {
            let nothing = format!("task '{}' has no log to follow", logs.slug);
            ApiError::new(LOG_NOT_FOUND, nothing)
        })?;
    match live {
        Some(log) if live_name.as_deref() == Some(name.as_str()) => {
            Ok(LogSource::Live { task: running, log })
        }
        _ => {
            let log: LogView = factory
                .query(project, Query::Log { task, name })?
                .try_into()?;
            Ok(LogSource::Ended(log.content))
        }
    }
}

fn command(verb: &str, task: String, body: &[u8]) -> Result<Command, HttpError> {
    Ok(match verb {
        "build" => Command::Build { task },
        "close" => Command::Close { task },
        "advance" => Command::Advance { task },
        "feedback" => {
            let request: FeedbackRequest = parse(body)?;
            Command::Feedback {
                task,
                text: request.text,
            }
        }
        "answer" => {
            let request: AnswerRequest = parse(body)?;
            Command::Answer {
                task,
                answers: request.answers,
                decisions: request.decisions,
                comment: request.comment,
            }
        }
        "edit" => {
            let request: EditRequest = parse(body)?;
            Command::Edit {
                task,
                description: request.description,
            }
        }
        "report" => {
            let request: ReportRequest = parse(body)?;
            Command::Report {
                task,
                outcome: request.outcome,
                reason: request.reason,
                risk: RiskInput {
                    complexity: request.complexity,
                    complexity_reason: request.complexity_reason,
                    deploy_steps: request.deploy_steps,
                    manual_rollback: request.manual_rollback,
                },
            }
        }
        "route" => {
            let request: RouteRequest = parse(body)?;
            Command::Route {
                task,
                route: request.route,
                reason: request.reason,
            }
        }
        "approve" => Command::Approve { task },
        "watch" => Command::Watch { task },
        other => return Err(HttpError::no_route(format_args!("verb '{other}'"))),
    })
}

async fn ask(factory: Factory, project: ProjectSelector, query: Query) -> Answer {
    run_blocking(move || factory.query(&project, query))
        .await
        .map(Json)
}

/// A query whose task views carry the problems the scheduler recorded and
/// whether their title is being made.
async fn ask_with_server_fields(
    factory: Factory,
    scheduler: Scheduler,
    project: ProjectSelector,
    query: Query,
) -> Answer {
    run_blocking(move || {
        let reply = factory.query(&project, query)?;
        let name = factory.project_name(&project)?;
        let reply = scheduler.with_problems(&name, reply);
        Ok(factory.with_title_pending(&name, reply))
    })
    .await
    .map(Json)
}

async fn change(factory: Factory, project: ProjectSelector, command: Command) -> Answer {
    run_blocking(move || factory.execute(&project, command))
        .await
        .map(Json)
}
