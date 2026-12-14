use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, RiskInput};
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::advance_view::AdvanceView;
use factory_core::views::gate_view::GateView;
use factory_core::views::history_view::HistoryView;
use factory_core::views::instructions_view::InstructionsView;
use factory_core::views::plan_view::PlanView;
use factory_core::views::remove_view::RemoveView;
use factory_core::views::task_view::{TaskListView, TaskView};
use factory_core::views::timeline_view::TimelineView;

use super::blocking::run_blocking;
use super::dto::{
    AddRequest, AnswerRequest, CancelRequest, EditRequest, FeedbackRequest, ReportRequest,
    RouteRequest, TaskListQuery, TaskQuery,
};
use super::error::HttpError;
use super::extract::{Body, OnTask, Params, RawBody, Segments, parse};
use super::reply::{ask, change, expected};
use super::{selector, task_named};
use crate::factory::Factory;
use crate::scheduler::Scheduler;

/// `GET /projects/{p}/tasks`, each task with the problem the scheduler
/// recorded for it.
pub async fn list(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments(project): Segments<String>,
    Params(params): Params<TaskListQuery>,
) -> Result<Json<TaskListView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let query = Query::List {
        waiting: params.waiting,
    };
    ask_with_server_fields(factory, scheduler, project, query).await
}

/// `POST /projects/{p}/tasks`.
pub async fn add(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(params): Params<TaskQuery>,
    Body(request): Body<AddRequest>,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let command = Command::Add {
        description: request.description,
        slug: request.slug,
        auto_build: request.auto_build.unwrap_or(false),
    };
    change(factory, project, command).await
}

/// `GET /projects/{p}/tasks/{t}`, with the problem the scheduler recorded
/// for the task.
pub async fn status(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask_with_server_fields(factory, scheduler, project, Query::Status { task }).await
}

/// `DELETE /projects/{p}/tasks/{t}`.
pub async fn remove(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<RemoveView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::Remove { task }).await
}

/// `GET …/history`.
pub async fn history(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<HistoryView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::History { task }).await
}

/// `GET …/timeline`.
pub async fn timeline(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<TimelineView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::Timeline { task }).await
}

/// `GET …/gate`. A gate that fails is still an answer: its view says so.
pub async fn gate(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<GateView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::Gate { task }).await
}

/// `GET …/instructions`.
pub async fn instructions(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<InstructionsView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::Instructions { task }).await
}

/// `GET …/plan`: the files under the task's plan path.
pub async fn plan(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<PlanView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::Plan { task }).await
}

/// `POST …/plan`: the verb `plan`, which shares its route with the plan's
/// files.
pub async fn start_planning(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::Plan { task }).await
}

/// `POST …/run`: starts the task's agent now, ahead of the queue. Answers
/// with the task once its run holds it. The verb takes nothing, but a body
/// a client sent with it is read: one left unread would cost the client
/// its connection.
pub async fn run(
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    RawBody(_): RawBody,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    run_blocking(move || scheduler.run(&project, task))
        .await
        .map(Json)
}

/// `POST …/cancel`: cancels the task, stopping first the agent the
/// scheduler runs on it, if any.
pub async fn cancel(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    RawBody(body): RawBody,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let request: CancelRequest = parse(&body)?;
    let command = Command::Cancel {
        task,
        force: request.force,
    };
    change(factory, project, command).await
}

/// `POST …/advance`. An advance that leaves the task where it was is still
/// an answer: its view says so. The verb takes nothing, but a body a client
/// sent with it is read.
pub async fn advance(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    RawBody(_): RawBody,
) -> Result<Json<AdvanceView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::Advance { task }).await
}

/// `POST …/{verb}`: build, feedback, answer, edit, close, report, route,
/// approve or watch, each answered with the task (`run`, `cancel` and
/// `advance` have routes of their own).
pub async fn act(
    State(factory): State<Factory>,
    Segments((project, task, verb)): Segments<(String, String, String)>,
    Params(params): Params<TaskQuery>,
    RawBody(body): RawBody,
) -> Result<Json<TaskView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let command = command(&verb, task, &body)?;
    change(factory, project, command).await
}

fn command(verb: &str, task: String, body: &[u8]) -> Result<Command, HttpError> {
    Ok(match verb {
        "build" => Command::Build { task },
        "close" => Command::Close { task },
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

/// A query whose task views carry the problems the scheduler recorded and
/// whether their title is being made.
async fn ask_with_server_fields<V>(
    factory: Factory,
    scheduler: Scheduler,
    project: ProjectSelector,
    query: Query,
) -> Result<Json<V>, HttpError>
where
    V: TryFrom<Reply, Error = ApiError> + Send + 'static,
{
    run_blocking(move || {
        let reply = factory.query(&project, query)?;
        let name = factory.project_name(&project)?;
        let reply = scheduler.with_problems(&name, reply);
        expected(factory.with_title_pending(&name, reply))
    })
    .await
    .map(Json)
}
