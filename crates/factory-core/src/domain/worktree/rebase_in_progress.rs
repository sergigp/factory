/// A rebase of a task's branch that stopped on a conflict and is still in
/// progress in its worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseInProgress {
    /// The files left with conflicts, by path.
    pub conflicting_files: Vec<String>,
}
