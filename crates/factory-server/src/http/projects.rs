use axum::Json;
use axum::extract::State;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::views::activity_view::ActivityView;
use factory_core::views::archive_stats_view::ArchiveStatsView;
use factory_core::views::archive_view::ArchiveView;
use factory_core::views::config_view::ConfigView;
use factory_core::views::init_view::InitView;
use factory_core::views::project_board_view::ProjectBoardListView;
use factory_core::views::project_view::ProjectListView;

use super::blocking::run_blocking;
use super::dto::{ActivityQuery, ArchiveQuery, BoardQuery, InitRequest, ProjectQuery};
use super::error::HttpError;
use super::extract::{Body, Params, Segments};
use super::reply::{ask, change, expected};
use super::{absolute, selector};
use crate::factory::Factory;
use crate::scheduler::Scheduler;

/// `GET /projects`: every project the factory is set up for.
pub async fn list(State(factory): State<Factory>) -> Result<Json<ProjectListView>, HttpError> {
    let nowhere = ProjectSelector::directory("");
    ask(factory, nowhere, Query::Projects).await
}

/// `POST /projects`: sets the factory up for a repository on the server's
/// machine.
pub async fn init(
    State(factory): State<Factory>,
    Body(request): Body<InitRequest>,
) -> Result<Json<InitView>, HttpError> {
    let repository = ProjectSelector::directory(absolute("repository", request.repository)?);
    change(factory, repository, Command::Init).await
}

/// `GET /projects/{p}/config`.
pub async fn config(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(params): Params<ProjectQuery>,
) -> Result<Json<ConfigView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    ask(factory, project, Query::Config).await
}

/// `GET /projects/{p}/activity`: what happened to the project's tasks,
/// newest first.
pub async fn activity(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(params): Params<ActivityQuery>,
) -> Result<Json<ActivityView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let activity = Query::Activity {
        before: params.before,
        limit: params.limit,
    };
    ask(factory, project, activity).await
}

/// `GET /projects/{p}/archive`: the project's archived tasks, newest
/// closed first, a page at a time.
pub async fn archive(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(params): Params<ArchiveQuery>,
) -> Result<Json<ArchiveView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let archive = Query::Archive {
        search: params.search,
        outcome: params.outcome,
        sort: params.sort,
        offset: params.offset,
        limit: params.limit,
    };
    ask(factory, project, archive).await
}

/// `GET /projects/{p}/archive/stats`.
pub async fn archive_stats(
    State(factory): State<Factory>,
    Segments(project): Segments<String>,
    Params(params): Params<ProjectQuery>,
) -> Result<Json<ArchiveStatsView>, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    ask(factory, project, Query::ArchiveStats).await
}

/// `GET /tasks`: the tasks of every project, each with the problem the
/// scheduler recorded for it and whether its title is being made.
pub async fn board(
    State(factory): State<Factory>,
    State(scheduler): State<Scheduler>,
    Params(params): Params<BoardQuery>,
) -> Result<Json<ProjectBoardListView>, HttpError> {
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
        expected(factory.with_title_pending("", reply))
    })
    .await
    .map(Json)
}
