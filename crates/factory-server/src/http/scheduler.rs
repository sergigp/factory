use axum::Json;
use axum::extract::State;
use factory_core::views::scheduler_view::SchedulerView;

use super::blocking::run_blocking;
use super::dto::{MoveRequest, PauseRequest};
use super::error::HttpError;
use super::extract::Body;
use crate::scheduler::{Scheduler, TaskKey};

type Answer = Result<Json<SchedulerView>, HttpError>;

/// `GET /scheduler`: what the scheduler is paused for, what runs and what
/// waits.
pub async fn status(State(scheduler): State<Scheduler>) -> Answer {
    run_blocking(move || scheduler.status()).await.map(Json)
}

/// `POST /scheduler/pause`: no agent is started for the project, or for
/// any when none is named.
pub async fn pause(
    State(scheduler): State<Scheduler>,
    Body(request): Body<PauseRequest>,
) -> Answer {
    run_blocking(move || scheduler.pause(request.project))
        .await
        .map(Json)
}

/// `POST /scheduler/resume`: agents are started again for the project, or
/// for every project when none is named.
pub async fn resume(
    State(scheduler): State<Scheduler>,
    Body(request): Body<PauseRequest>,
) -> Answer {
    run_blocking(move || scheduler.resume(request.project))
        .await
        .map(Json)
}

/// `POST /scheduler/queue/move`: puts a queued task at a place of the queue.
pub async fn move_in_queue(
    State(scheduler): State<Scheduler>,
    Body(request): Body<MoveRequest>,
) -> Answer {
    let key = TaskKey {
        project: request.project,
        task: request.task,
    };
    run_blocking(move || scheduler.move_in_queue(key, request.position))
        .await
        .map(Json)
}
