use axum::Json;
use axum::extract::State;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

use super::blocking::run_blocking;
use super::dto::{InitRequest, RequestQuery};
use super::error::HttpError;
use super::extract::{Body, Params, Segments};
use super::{absolute, selector};
use crate::factory::Factory;
use crate::scheduler::Scheduler;

/// `GET /projects`: every project the factory is set up for.
pub async fn list(State(factory): State<Factory>) -> Result<Json<Reply>, HttpError> {
    let nowhere = ProjectSelector::directory("");
    run_blocking(move || factory.query(&nowhere, Query::Projects))
        .await
        .map(Json)
}

/// `POST /projects`: sets the factory up for a repository on the server's
/// machine.
pub async fn init(
    State(factory): State<Factory>,
    Body(request): Body<InitRequest>,
) -> Result<Json<Reply>, HttpError> {
    let repository = ProjectSelector::directory(absolute("repository", request.repository)?);
    run_blocking(move || factory.execute(&repository, Command::Init))
        .await
        .map(Json)
}

/// `GET /projects/{p}/config`.
pub async fn config(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError> {
    let project = selector(project, &query)?;
    run_blocking(move || factory.query(&project, Query::Config))
        .await
        .map(Json)
}

/// `GET /projects/{p}/activity`: what happened to the project's tasks,
/// newest first.
pub async fn activity(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError> {
    let project = selector(project, &query)?;
    let activity = Query::Activity {
        before: query.before,
        limit: query.limit,
    };
    run_blocking(move || factory.query(&project, activity))
        .await
        .map(Json)
}

/// `GET /projects/{p}/archive`: the project's archived tasks, newest
/// closed first, a page at a time.
pub async fn archive(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError> {
    let project = selector(project, &query)?;
    let archive = Query::Archive {
        search: query.search,
        outcome: query.outcome,
        sort: query.sort,
        offset: query.offset,
        limit: query.limit,
    };
    run_blocking(move || factory.query(&project, archive))
        .await
        .map(Json)
}

/// `GET /projects/{p}/archive/stats`.
pub async fn archive_stats(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(query): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError> {
    let project = selector(project, &query)?;
    run_blocking(move || factory.query(&project, Query::ArchiveStats))
        .await
        .map(Json)
}

/// `GET /tasks`: the tasks of every project, each with the problem the
/// scheduler recorded for it and whether its title is being made.
pub async fn board(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Params(params): Params<RequestQuery>,
) -> Result<Json<Reply>, HttpError> {
    let project = ProjectSelector {
        directory: Default::default(),
        project: params.project,
    };
    let query = Query::ListAll {
        waiting: params.waiting,
    };
    run_blocking(move || {
        let reply = factory.query(&project, query)?;
        let reply = scheduler.with_problems("", reply);
        Ok(factory.with_title_pending("", reply))
    })
    .await
    .map(Json)
}
