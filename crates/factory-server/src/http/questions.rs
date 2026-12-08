use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, QuestionInput};
use factory_core::api::query::Query;
use factory_core::views::question_view::{QuestionListView, QuestionView};

use super::dto::{QuestionListQuery, TaskQuery};
use super::error::HttpError;
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/questions`.
pub async fn list(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<QuestionListQuery>,
) -> Result<Json<QuestionListView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let query = Query::QuestionList {
        task,
        open: params.open,
    };
    ask(factory, project, query).await
}

/// `POST …/questions`.
pub async fn add(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
    Body(question): Body<QuestionInput>,
) -> Result<Json<QuestionView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::QuestionAdd { task, question }).await
}
