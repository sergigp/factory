/// Where a task's plan was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanSource {
    /// The task's plan folder in its worktree, as it is now.
    Worktree,
    /// Another folder, relative to the repository root: the change's archive
    /// in the worktree (`branch` None), or a folder committed on `branch`.
    Folder {
        folder: String,
        branch: Option<String>,
    },
}
