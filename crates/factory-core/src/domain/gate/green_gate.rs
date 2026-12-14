use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::services::gate_checker::short;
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
    pub fn covers(&self, worktree: &WorktreeState) -> bool {
        worktree.is_clean() && worktree.head == self.commit
    }

    /// What a command skipped on this gate's commit says, e.g.
    /// `skipped: 3f2a1c0 passed the building gate`.
    pub fn skipped_detail(&self) -> String {
        format!(
            "skipped: {} passed the {} gate",
            short(&self.commit),
            self.phase
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::now;

    #[test]
    fn it_should_cover_a_clean_worktree_at_its_commit() {
        assert!(green().covers(&worktree("3f2a1c0d9e8f", 0)));
    }

    #[test]
    fn it_should_not_cover_another_commit_or_uncommitted_files() {
        let covered = [worktree("0a1b2c3d4e5f", 0), worktree("3f2a1c0d9e8f", 1)]
            .map(|state| green().covers(&state));

        assert_eq!(covered, [false, false]);
    }

    fn green() -> GreenGate {
        GreenGate {
            commit: "3f2a1c0d9e8f".to_string(),
            phase: Phase::Building,
            at: now(),
        }
    }

    fn worktree(head: &str, uncommitted_files: u32) -> WorktreeState {
        WorktreeState {
            path: "/worktrees/add-due-dates".to_string(),
            uncommitted_files,
            commits_ahead: 1,
            head: head.to_string(),
        }
    }
}
