use serde::{Deserialize, Serialize};

use super::TaskKey;

/// The tasks placed by a move, in queue order. Serialised as an array of `{project, task}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QueueOrder(Vec<TaskKey>);

impl QueueOrder {
    /// The tasks of `queue` in order, `key` taken out and put back at `position`, or last.
    pub fn moved(queue: &[TaskKey], key: &TaskKey, position: usize) -> Self {
        Self::default()
    }

    /// `waiting` (already in the usual order) with the placed tasks first, in this order;
    /// the others keep their order.
    pub fn arrange(&self, waiting: Vec<(TaskKey, String)>) -> Vec<(TaskKey, String)> {
        waiting
    }

    /// Only the places of the tasks in `queued`.
    pub fn kept(self, queued: &[TaskKey]) -> Self {
        self
    }

    /// Without the place of `key`.
    pub fn without(self, key: &TaskKey) -> Self {
        self
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
