//! What most handlers do once they read their request: ask the factory a
//! query, or have it execute a command, and answer with its reply.

use axum::Json;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

use super::blocking::run_blocking;
use super::error::HttpError;
use crate::factory::Factory;

pub type Answer = Result<Json<Reply>, HttpError>;

pub async fn ask(factory: Factory, project: ProjectSelector, query: Query) -> Answer {
    run_blocking(move || factory.query(&project, query))
        .await
        .map(Json)
}

pub async fn change(factory: Factory, project: ProjectSelector, command: Command) -> Answer {
    run_blocking(move || factory.execute(&project, command))
        .await
        .map(Json)
}
