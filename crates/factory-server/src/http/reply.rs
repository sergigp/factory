//! What most handlers do once they read their request: ask the factory a
//! query, or have it execute a command, and answer with the view its reply
//! carries.

use axum::Json;
use factory_core::api::command::Command;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

use super::blocking::run_blocking;
use super::error::HttpError;
use crate::factory::Factory;

pub async fn ask<V>(
    factory: Factory,
    project: ProjectSelector,
    query: Query,
) -> Result<Json<V>, HttpError>
where
    V: TryFrom<Reply, Error = ApiError> + Send + 'static,
{
    run_blocking(move || expected(factory.query(&project, query)?))
        .await
        .map(Json)
}

pub async fn change<V>(
    factory: Factory,
    project: ProjectSelector,
    command: Command,
) -> Result<Json<V>, HttpError>
where
    V: TryFrom<Reply, Error = ApiError> + Send + 'static,
{
    run_blocking(move || expected(factory.execute(&project, command)?))
        .await
        .map(Json)
}

/// The view a handler's verb answers with: any other is the server's own
/// failure, `internal`.
pub fn expected<V: TryFrom<Reply, Error = ApiError>>(reply: Reply) -> Result<V, ApiError> {
    reply.try_into()
}
