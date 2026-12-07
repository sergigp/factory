use axum::extract::State;
use factory_core::api::command::{Command, QuestionInput};
use factory_core::api::query::Query;

use super::dto::RequestQuery;
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{Answer, ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/questions`.
pub async fn list(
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
pub async fn add(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
    Body(question): Body<QuestionInput>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    change(factory, project, Command::QuestionAdd { task, question }).await
}
