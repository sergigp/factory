use super::{Scheduler, TaskKey};
use crate::events::{Event, EventKind};

impl Scheduler {
    pub(super) fn publish(&self, key: &TaskKey, kind: EventKind) {
        self.inner.events.publish(Event {
            project: key.project.clone(),
            task: Some(key.task.clone()),
            kind,
        });
    }

    /// Says whether the task waits on a human after a phase of its run:
    /// `waits-on-human` if it does and nothing said so yet.
    pub(super) fn publish_wait(&self, key: &TaskKey, on_human: bool) {
        let events = &self.inner.events;
        if on_human {
            events.publish_wait_on_human(&key.project, &key.task);
        } else {
            events.wait_on_human_ended(&key.project, &key.task);
        }
    }
}
