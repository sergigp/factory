use crate::domain::worktree::worktree::MISSING_WORKTREE;

/// The result of one objective check: it passes or it fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

impl GateCheck {
    pub fn pass(name: &str, detail: impl Into<String>) -> Self {
        Self {
            name: name.to_string(),
            passed: true,
            detail: detail.into(),
        }
    }

    pub fn fail(name: &str, detail: impl Into<String>) -> Self {
        Self {
            name: name.to_string(),
            passed: false,
            detail: detail.into(),
        }
    }

    /// A check that could not run: the task's worktree is gone.
    pub fn worktree_missing(name: &str) -> Self {
        Self::fail(name, MISSING_WORKTREE)
    }
}
