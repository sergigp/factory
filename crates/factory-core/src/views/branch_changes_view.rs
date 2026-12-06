use serde::{Deserialize, Serialize};

use crate::domain::worktree::branch_changes::BranchChanges;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchChangesView {
    pub files: u32,
    pub insertions: u32,
    pub deletions: u32,
}

impl From<BranchChanges> for BranchChangesView {
    fn from(changes: BranchChanges) -> Self {
        Self {
            files: changes.files,
            insertions: changes.insertions,
            deletions: changes.deletions,
        }
    }
}
