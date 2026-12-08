use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::log_view::{LogListView, LogView};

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
            ApiError::new(ErrorCode::LogNotFound, nothing)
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
