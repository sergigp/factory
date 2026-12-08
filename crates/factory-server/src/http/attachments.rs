use axum::Json;
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderName};
use factory_core::api::command::Command;
use factory_core::api::query::Query;
use factory_core::views::attachment_view::{AttachmentContentView, AttachmentView};

use super::blocking::run_blocking;
use super::dto::{AttachQuery, TaskQuery};
use super::error::HttpError;
use super::extract::{OnTask, Params, RawBody, Segments};
use super::reply::{change, expected};
use super::{selector, task_named};
use crate::factory::Factory;

/// The name of an image sent without one.
const UNNAMED_IMAGE: &str = "image";

/// `POST …/attachments?name=`: the body is the image, `Content-Type` its
/// media type; no name is `image`.
pub async fn attach(
    State(factory): State<Factory>,
    Segments((project, task)): OnTask,
    Params(params): Params<AttachQuery>,
    headers: HeaderMap,
    RawBody(body): RawBody,
) -> Result<Json<AttachmentView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let media_type = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let command = Command::Attach {
        task,
        name: params.name.unwrap_or_else(|| UNNAMED_IMAGE.to_string()),
        media_type,
        content: body.to_vec(),
    };
    change(factory, project, command).await
}

/// `DELETE …/attachments/{name}`.
pub async fn detach(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(params): Params<TaskQuery>,
) -> Result<Json<AttachmentView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    change(factory, project, Command::Detach { task, name }).await
}

/// `GET …/attachments/{name}`: the image's bytes, with its media type.
pub async fn show(
    State(factory): State<Factory>,
    Segments((project, task, name)): Segments<(String, String, String)>,
    Params(params): Params<TaskQuery>,
) -> Result<([(HeaderName, String); 1], Vec<u8>), HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let image: AttachmentContentView =
        run_blocking(move || expected(factory.query(&project, Query::Attachment { task, name })?))
            .await?;
    Ok(([(CONTENT_TYPE, image.media_type)], image.content))
}
