use serde::{Deserialize, Serialize};

use super::TaskKey;

/// The tasks placed by a move, in queue order. Serialised as an array of `{project, task}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QueueOrder(Vec<TaskKey>);

impl QueueOrder {
    /// The tasks of `queue` in order, `key` taken out and put back at `position`, or last.
    pub fn moved(queue: &[TaskKey], key: &TaskKey, position: usize) -> Self {
        let others: Vec<&TaskKey> = queue.iter().filter(|task| *task != key).collect();
        let (before, after) = others.split_at(position.min(others.len()));
        Self(
            (before.iter().copied())
                .chain([key])
                .chain(after.iter().copied())
                .cloned()
                .collect(),
        )
    }

    /// `waiting` (already in the usual order) with the placed tasks first, in this order;
    /// the others keep their order.
    pub fn arrange(&self, waiting: Vec<(TaskKey, String)>) -> Vec<(TaskKey, String)> {
        let (mut placed, others): (Vec<_>, Vec<_>) = waiting
            .into_iter()
            .partition(|(task, _)| self.place_of(task).is_some());
        placed.sort_by_key(|(task, _)| self.place_of(task));
        placed.into_iter().chain(others).collect()
    }

    /// Only the places of the tasks in `queued`.
    pub fn kept(self, queued: &[TaskKey]) -> Self {
        Self(
            self.0
                .into_iter()
                .filter(|placed| queued.contains(placed))
                .collect(),
        )
    }

    /// Without the place of `key`.
    pub fn without(self, key: &TaskKey) -> Self {
        Self(self.0.into_iter().filter(|placed| placed != key).collect())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn place_of(&self, key: &TaskKey) -> Option<usize> {
        self.0.iter().position(|placed| placed == key)
    }
}
