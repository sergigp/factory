use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, FindingInput};
use factory_core::api::query::Query;
use factory_core::views::finding_view::{FindingListView, FindingView};

use super::dto::{FixedRequest, TaskQuery};
use super::error::HttpError;
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/findings`.
pub async fn list(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<FindingListView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let query = Query::FindingList {
        task,
        markdown: false,
    };
    ask(factory, project, query).await
}

/// `POST …/findings`.
pub async fn record(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    Body(finding): Body<FindingInput>,
) -> Result<Json<FindingView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::FindingAdd { task, finding }).await
}

/// `POST …/findings/fixed`.
pub async fn fix(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    Body(request): Body<FixedRequest>,
) -> Result<Json<FindingListView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let command = Command::FindingFixed {
        task,
        ids: request.ids,
    };
    change(factory, project, command).await
}
