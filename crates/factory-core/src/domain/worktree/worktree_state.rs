/// What the factory observes in a task's worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeState {
    pub path: String,
    /// Modified, staged and untracked files.
    pub uncommitted_files: u32,
    /// Commits on the task's branch that its base branch does not have.
    pub commits_ahead: u32,
    /// The commit the task's branch is at.
    pub head: String,
}

impl WorktreeState {
    pub fn is_clean(&self) -> bool {
        self.uncommitted_files == 0
    }

    pub fn has_commits(&self) -> bool {
        self.commits_ahead > 0
    }
}
