use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::views::followed_log_view::FollowedLogView;
use factory_core::views::log_view::{LogListView, LogView};

use super::blocking::run_blocking;
use super::dto::LogsQuery;
use super::error::HttpError;
use super::extract::{OnTask, Params, Segments};
use super::log_stream::{self, LogLines, LogSource};
use super::reply::{ask, expected};
use super::{selector, task_named};
use crate::factory::Factory;
use crate::scheduler::{Scheduler, TaskKey};

/// What `GET …/logs` answers with: the list of the task's logs, one log's
/// content, or a log as a stream.
pub enum LogsAnswer {
    List(Json<LogListView>),
    Log(Json<LogView>),
    Lines(LogLines),
}

impl IntoResponse for LogsAnswer {
    fn into_response(self) -> Response {
        match self {
            Self::List(list) => list.into_response(),
            Self::Log(log) => log.into_response(),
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
    Params(params): Params<LogsQuery>,
) -> Result<LogsAnswer, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    if params.follow {
        let source = run_blocking(move || followed(&factory, &project, task, params.name)).await?;
        return Ok(LogsAnswer::Lines(log_stream::lines(
            scheduler,
            source,
            params.tail,
        )));
    }
    match params.name {
        Some(name) => {
            let log = ask(factory, project, Query::Log { task, name }).await?;
            Ok(LogsAnswer::Log(log))
        }
        None => {
            let list = ask(factory, project, Query::Logs { task }).await?;
            Ok(LogsAnswer::List(list))
        }
    }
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
    match expected(factory.query(project, query)?)? {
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
