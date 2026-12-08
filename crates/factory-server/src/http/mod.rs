//! The HTTP adapter: one route per verb of the core's API and of the
//! scheduler, under `/api/v1`. Bodies are the core's views; a refusal is
//! `{ "error", "code" }` with the status of its code. Outside `/api` is
//! the web UI's.

mod attachments;
mod blocking;
mod comments;
pub mod dto;
pub mod error;
mod events;
mod extract;
mod findings;
pub mod hosts;
mod log_stream;
mod logs;
pub mod origins;
mod projects;
mod questions;
mod reply;
mod scheduler;
mod tasks;
#[cfg(test)]
mod tests;
mod version;
mod web_ui;

use std::path::PathBuf;

use axum::Router;
use axum::extract::{DefaultBodyLimit, FromRef, OriginalUri};
use axum::http::Method;
use axum::middleware;
use axum::routing::{get, post};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::domain::attachment::image_bytes::MAX_IMAGE_BYTES;

use crate::events::EventBus;
use crate::factory::Factory;
use crate::scheduler::Scheduler;
use crate::{API_ROOT, ELSEWHERE};
use error::HttpError;
use hosts::AllowedHosts;
use origins::AllowedOrigins;
use web_ui::Page;

/// Where the API lives, whatever its version: the web UI has the rest.
const API_SPACE: &str = "api";

const MISSING_DIRECTORY: &str = "name a project, or say where you work: /projects/-/… needs the `project` or the `directory` query parameter";

/// What the handlers are given: each takes only the part it uses.
#[derive(Clone)]
struct ApiServices {
    factory: Factory,
    events: EventBus,
    scheduler: Scheduler,
}

impl FromRef<ApiServices> for Scheduler {
    fn from_ref(services: &ApiServices) -> Self {
        services.scheduler.clone()
    }
}

impl FromRef<ApiServices> for Factory {
    fn from_ref(services: &ApiServices) -> Self {
        services.factory.clone()
    }
}

impl FromRef<ApiServices> for EventBus {
    fn from_ref(services: &ApiServices) -> Self {
        services.events.clone()
    }
}

/// Every route of the API, and the web UI everywhere outside `/api`.
/// Whatever else is asked for is refused as JSON too. So is a request sent
/// to a name outside `hosts`, whatever it asks for, and whatever a web page
/// of an origin outside `origins` asks under `/api`, a route of the API or
/// not.
pub fn router(
    factory: Factory,
    scheduler: Scheduler,
    origins: AllowedOrigins,
    hosts: AllowedHosts,
) -> Router {
    let events = factory.events();
    let task = "/projects/{project}/tasks/{task}";
    let api = Router::new()
        .route("/version", get(version::show))
        .route("/events", get(events::stream))
        .route("/scheduler", get(scheduler::status))
        .route("/scheduler/pause", post(scheduler::pause))
        .route("/scheduler/resume", post(scheduler::resume))
        .route("/scheduler/queue/move", post(scheduler::move_in_queue))
        .route("/projects", get(projects::list).post(projects::init))
        .route("/tasks", get(projects::board))
        .route("/projects/{project}/config", get(projects::config))
        .route("/projects/{project}/activity", get(projects::activity))
        .route("/projects/{project}/archive", get(projects::archive))
        .route(
            "/projects/{project}/archive/stats",
            get(projects::archive_stats),
        )
        .route(
            "/projects/{project}/tasks",
            get(tasks::list).post(tasks::add),
        )
        .route(task, get(tasks::status).delete(tasks::remove))
        .route(&format!("{task}/history"), get(tasks::history))
        .route(&format!("{task}/gate"), get(tasks::gate))
        .route(&format!("{task}/instructions"), get(tasks::instructions))
        .route(
            &format!("{task}/plan"),
            get(tasks::plan).post(tasks::start_planning),
        )
        .route(&format!("{task}/logs"), get(logs::show))
        .route(&format!("{task}/timeline"), get(tasks::timeline))
        .route(
            &format!("{task}/questions"),
            get(questions::list).post(questions::add),
        )
        .route(
            &format!("{task}/findings"),
            get(findings::list).post(findings::record),
        )
        .route(&format!("{task}/findings/fixed"), post(findings::fix))
        .route(&format!("{task}/comments"), get(comments::list))
        .route(
            &format!("{task}/comments/{{comment}}"),
            post(comments::record),
        )
        .route(&format!("{task}/events"), get(events::stream_of_task))
        .route(&format!("{task}/run"), post(tasks::run))
        .route(&format!("{task}/cancel"), post(tasks::cancel))
        .route(
            &format!("{task}/attachments"),
            post(attachments::attach).layer(DefaultBodyLimit::max(MAX_IMAGE_BYTES)),
        )
        .route(
            &format!("{task}/attachments/{{name}}"),
            get(attachments::show).delete(attachments::detach),
        )
        .route(&format!("{task}/advance"), post(tasks::advance))
        .route(&format!("{task}/{{verb}}"), post(tasks::act))
        .method_not_allowed_fallback(no_method)
        .with_state(ApiServices {
            factory,
            events,
            scheduler,
        });
    Router::new()
        .nest(API_ROOT, api)
        .fallback(no_route)
        .layer(middleware::from_fn_with_state(origins, origins::guard))
        .layer(middleware::from_fn_with_state(hosts, hosts::guard))
}

/// The project a request is about: the one its route names, or, when the
/// route has `-` in its place, the one the query names (`named`), or else
/// the one of the `directory` the caller works in. A name is never taken
/// for "no project": only its absence is.
fn selector(
    project: String,
    named: Option<String>,
    directory: Option<PathBuf>,
) -> Result<ProjectSelector, HttpError> {
    let directory = directory
        .map(|directory| absolute("directory", directory))
        .transpose()?;
    let named = match project.as_str() {
        ELSEWHERE => named,
        _ => Some(project),
    };
    match (named, directory) {
        (None, None) => Err(HttpError::invalid_input(MISSING_DIRECTORY)),
        (None, Some(directory)) => Ok(ProjectSelector::directory(directory)),
        (Some(name), directory) => {
            Ok(ProjectSelector::directory(directory.unwrap_or_default()).named(name))
        }
    }
}

/// The task a request is about: the one its route names, or, when the
/// route has `-` in its place, the one the query names.
fn task_named(task: String, named: Option<String>) -> String {
    match (task.as_str(), named) {
        (ELSEWHERE, Some(named)) => named,
        _ => task,
    }
}

/// A path on the server's machine means the same wherever the server was
/// started only if it is absolute.
fn absolute(what: &str, path: PathBuf) -> Result<PathBuf, HttpError> {
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(HttpError::invalid_input(format!(
            "`{what}` must be an absolute path on the server's machine, not '{}'",
            path.display()
        )))
    }
}

/// What no route of the API answers: a page of the web UI when one is
/// read outside `/api`, and else the refusal of a route that does not
/// exist. A path under `/api` is never the web UI's, so a client that
/// asks for a route the API does not have is told so, as JSON.
async fn no_route(method: Method, OriginalUri(uri): OriginalUri) -> Result<Page, HttpError> {
    let path = uri.path();
    let reads = method == Method::GET || method == Method::HEAD;
    match reads && !is_of_the_api(path) {
        true => web_ui::page(path),
        false => Err(HttpError::no_route(format_args!("route {path}"))),
    }
}

/// Whether `path` leads under `/api`, however it is written: a client
/// whose address of the server ends with a `/` asks for `//api/…`.
fn is_of_the_api(path: &str) -> bool {
    path.split('/')
        .find(|segment| !segment.is_empty() && *segment != ".")
        == Some(API_SPACE)
}

async fn no_method(method: Method, OriginalUri(uri): OriginalUri) -> HttpError {
    HttpError::no_method(format_args!("{method} {}", uri.path()))
}
