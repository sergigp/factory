use axum::Json;
use axum::extract::State;
use factory_core::api::command::{Command, CommentOutcomeInput};
use factory_core::api::query::Query;
use factory_core::views::comment_view::{CommentListView, CommentView};

use super::dto::{CommentOutcomeRequest, TaskQuery};
use super::error::HttpError;
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/comments`.
pub async fn list(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<TaskQuery>,
) -> Result<Json<CommentListView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    ask(factory, project, Query::Comments { task }).await
}

/// `POST …/comments/{comment}`.
pub async fn record(
    State(factory): State<Factory>,
    Segments((project, task, comment)): Segments<(String, String, String)>,
    Params(params): Params<TaskQuery>,
    Body(request): Body<CommentOutcomeRequest>,
) -> Result<Json<CommentView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let command = Command::Comment {
        task,
        comment,
        outcome: CommentOutcomeInput {
            outcome: request.outcome,
            note: request.note,
            reply: request.reply,
            finding: request.finding,
            question: request.question,
        },
    };
    change(factory, project, command).await
}
