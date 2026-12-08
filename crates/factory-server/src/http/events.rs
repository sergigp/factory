use std::convert::Infallible;
use std::pin::Pin;
use std::time::Duration;

use axum::extract::State;
use axum::response::sse::{Event as SseEvent, KeepAlive, KeepAliveStream, Sse};
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::{Stream, StreamExt};

use super::blocking::run_blocking;
use super::dto::TaskQuery;
use super::error::HttpError;
use super::extract::{Params, Segments};
use super::{selector, task_named};
use crate::events::{Event, EventBus};
use crate::factory::Factory;

/// How long a stream stays silent before it says it is alive.
const KEEP_ALIVE_EVERY: Duration = Duration::from_secs(15);

type EventStream =
    Sse<KeepAliveStream<Pin<Box<dyn Stream<Item = Result<SseEvent, Infallible>> + Send>>>>;

/// `GET /events`: every event from now on, as Server-Sent Events whose
/// data is the event as JSON. A listener that falls too far behind loses
/// the oldest events.
pub async fn stream(State(events): State<EventBus>) -> EventStream {
    sent(&events, |_| true)
}

/// `GET …/tasks/{t}/events`: the events of one task from now on. A
/// project or a task that cannot be found is refused as reading the task
/// would be, before anything is streamed; the listener subscribes first,
/// so nothing published while it is checked is lost.
pub async fn stream_of_task(
    State(factory): State<Factory>,
    State(events): State<EventBus>,
    Segments((project, task)): Segments<(String, String)>,
    Params(params): Params<TaskQuery>,
) -> Result<EventStream, HttpError> {
    let project = selector(project, params.project, params.directory)?;
    let task = task_named(task, params.task);
    let listening = events.subscribe();
    let project = followed_project(factory, project, task.clone()).await?;
    let about = move |event: &Event| {
        event.project == project && event.task.as_deref() == Some(task.as_str())
    };
    Ok(sent_from(listening, about))
}

/// The name of the project whose task is followed, once the task is found
/// as reading it would find it.
async fn followed_project(
    factory: Factory,
    project: ProjectSelector,
    task: String,
) -> Result<String, HttpError> {
    run_blocking(move || {
        factory.query(&project, Query::Status { task })?;
        factory.project_name(&project)
    })
    .await
}

fn sent(events: &EventBus, wanted: impl Fn(&Event) -> bool + Send + 'static) -> EventStream {
    sent_from(events.subscribe(), wanted)
}

fn sent_from(
    listening: tokio::sync::broadcast::Receiver<Event>,
    wanted: impl Fn(&Event) -> bool + Send + 'static,
) -> EventStream {
    let events = BroadcastStream::new(listening)
        .filter_map(Result::ok)
        .filter(move |event| wanted(event))
        .filter_map(|event| SseEvent::default().json_data(event).ok())
        .map(Ok);
    Sse::new(Box::pin(events) as _).keep_alive(keep_alive())
}

/// A message named `keep-alive`, data `keep-alive`, after `KEEP_ALIVE_EVERY` of silence.
fn keep_alive() -> KeepAlive {
    KeepAlive::new()
        .interval(KEEP_ALIVE_EVERY)
        .event(SseEvent::default().event("keep-alive").data("keep-alive"))
}
