use axum::extract::State;
use factory_core::api::command::{Command, CommentOutcomeInput};
use factory_core::api::query::Query;

use super::dto::{CommentOutcomeRequest, RequestQuery};
use super::extract::{Body, OnTask, Params, Segments};
use super::reply::{Answer, ask, change};
use super::{selector, task_named};
use crate::factory::Factory;

/// `GET …/comments`.
pub async fn list(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(query): Params<RequestQuery>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
    ask(factory, project, Query::Comments { task }).await
}

/// `POST …/comments/{comment}`.
pub async fn record(
    State(factory): State<Factory>,
    Segments((project, task, comment)): Segments<(String, String, String)>,
    Params(query): Params<RequestQuery>,
    Body(request): Body<CommentOutcomeRequest>,
) -> Answer {
    let project = selector(project, &query)?;
    let task = task_named(task, &query);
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
