use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, RiskInput};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::views::task_view::TaskView;

use super::blocking::run_blocking;
use super::dto::{
    AddRequest, AnswerRequest, CancelRequest, EditRequest, FeedbackRequest, ReportRequest,
    RequestQuery, RouteRequest,
};
use super::error::HttpError;
use super::extract::{Body, OnTask, Params, RawBody, Segments, parse};
use super::reply::{Answer, ask, change};
use super::{selector, task_named};
use crate::factory::Factory;
use crate::scheduler::{Scheduler, TaskKey};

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
