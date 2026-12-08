use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::followed_log_view::FollowedLogView;

use super::blocking::run_blocking;
use super::dto::RequestQuery;
use super::error::HttpError;
use super::extract::{OnTask, Params, Segments};
use super::log_stream::{self, LogLines, LogSource};
use super::reply::ask;
use super::{selector, task_named};
use crate::factory::Factory;
use crate::scheduler::{Scheduler, TaskKey};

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

/// `GET …/logs`: the task's session logs, or with `name` one log's content.
/// With `follow`, a log as a stream of its lines, which goes on while its
/// session runs: the log named, or else the one of the session at work,
/// or else the newest.
pub async fn show(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Result<LogsAnswer, HttpError> {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    if query.follow {
        let source = run_blocking(move || followed(&factory, &project, task, query.name)).await?;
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

/// Which log to follow, as the factory says, and whether a session is
/// still writing it.
fn followed(
    factory: &Factory,
    project: &ProjectSelector,
    task: String,
    name: Option<String>,
) -> Result<LogSource, ApiError> {
    let query = Query::FollowedLog {
        task: task.clone(),
        name,
    };
    match factory.query(project, query)?.try_into()? {
        FollowedLogView::Live { log } => {
            let task = TaskKey {
                project: factory.project_name(project)?,
                task,
            };
            Ok(LogSource::Live { task, log })
        }
        FollowedLogView::Ended(log) => Ok(LogSource::Ended(log.content)),
    }
}
