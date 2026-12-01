use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, FindingInput, QuestionInput};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

use super::blocking::run_blocking;
use super::dto::{
    AddRequest, AnswerRequest, CancelRequest, FeedbackRequest, FixedRequest, ReportRequest,
    RequestQuery,
};
use super::error::HttpError;
use super::extract::{Body, Params, RawBody, Segments, parse};
use super::{selector, task_named};
use crate::factory::Factory;

type Answer = Result<Json<Reply>, HttpError>;
type OnTask = Segments<(String, String)>;

/// `GET /projects/{p}/tasks`.
pub async fn list(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let query = Query::List {
        waiting: query.waiting,
    };
    ask(factory, project, query).await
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

/// `GET /projects/{p}/tasks/{t}`.
pub async fn status(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Status { task }).await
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
pub async fn logs(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    let query = match query.name {
        Some(name) => Query::Log { task, name },
        None => Query::Logs { task },
    };
    ask(factory, project, query).await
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

/// `POST …/{verb}`: build, feedback, answer, close, cancel, report or
/// advance. An `advance` that leaves the task where it was is still an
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
        "cancel" => {
            let request: CancelRequest = parse(body)?;
            Command::Cancel {
                task,
                force: request.force,
            }
        }
        "report" => {
            let request: ReportRequest = parse(body)?;
            Command::Report {
                task,
                outcome: request.outcome,
                reason: request.reason,
            }
        }
        other => return Err(HttpError::no_route(format_args!("verb '{other}'"))),
    })
}

async fn ask(factory: Factory, project: ProjectSelector, query: Query) -> Answer {
    run_blocking(move || factory.query(&project, query))
        .await
        .map(Json)
}

async fn change(factory: Factory, project: ProjectSelector, command: Command) -> Answer {
    run_blocking(move || factory.execute(&project, command))
        .await
        .map(Json)
}
