use std::convert::Infallible;

use axum::extract::State;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::{Stream, StreamExt};

use crate::events::EventBus;

/// Every event from now on, as Server-Sent Events whose data is the event
/// as JSON. A listener that falls too far behind loses the oldest events.
pub async fn stream(
    State(events): State<EventBus>,
) -> Sse<impl Stream<Item = Result<SseEvent, Infallible>>> {
    let events = BroadcastStream::new(events.subscribe())
        .filter_map(Result::ok)
        .filter_map(|event| SseEvent::default().json_data(event).ok())
        .map(Ok);
    Sse::new(events).keep_alive(KeepAlive::default())
}
