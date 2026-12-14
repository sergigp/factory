use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::task::phase::Phase;
use crate::domain::worktree::worktree_state::WorktreeState;

/// The last gate of a task that passed with its build, test and lint
/// commands, and the commit its clean worktree was at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GreenGate {
    pub commit: String,
    pub phase: Phase,
    pub at: DateTime<Utc>,
}

impl GreenGate {
    /// Whether the worktree is clean at exactly this commit, so the
    /// commands need not run again.
    pub fn covers(&self, _worktree: &WorktreeState) -> bool {
        false
    }

    /// What a command skipped on this gate's commit says, e.g.
    /// `skipped: 3f2a1c0 passed the building gate`.
    pub fn skipped_detail(&self) -> String {
        String::new()
    }
}
