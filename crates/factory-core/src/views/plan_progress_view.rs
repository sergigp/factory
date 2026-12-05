use serde::{Deserialize, Serialize};

use crate::domain::task::plan_progress::PlanProgress;

/// How many checklist tasks of a building task's plan are done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanProgressView {
    pub done: usize,
    pub total: usize,
}

impl From<PlanProgress> for PlanProgressView {
    fn from(progress: PlanProgress) -> Self {
        Self {
            done: progress.done,
            total: progress.total,
        }
    }
}
