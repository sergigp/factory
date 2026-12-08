/// A task's branch on `origin`, next to the head the worktree last saw
/// there when it fetched or pushed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteBranch {
    /// The commit the branch is at on `origin`; None if it is not there.
    pub head: Option<String>,
    /// The commit the worktree last saw it at; None if it never saw it.
    pub last_seen_head: Option<String>,
}

impl RemoteBranch {
    /// Someone pushed to it, or deleted it, since the worktree last saw it:
    /// a push with a lease is refused.
    pub fn has_moved(&self) -> bool {
        self.head != self.last_seen_head
    }
}
