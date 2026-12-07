use axum::extract::State;
use factory_core::api::command::{Command, FindingInput};
use factory_core::api::query::Query;

use super::dto::{FixedRequest, RequestQuery};
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{Answer, ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/findings`.
pub async fn list(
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
pub async fn record(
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
pub async fn fix(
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
