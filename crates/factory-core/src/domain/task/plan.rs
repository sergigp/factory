use crate::domain::task::plan_file::PlanFile;
use crate::domain::task::plan_source::PlanSource;

/// A task's plan: its files, by path relative to the folder read, and where
/// it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub source: PlanSource,
    pub files: Vec<PlanFile>,
}

impl Plan {
    /// No file, from the worktree: what a task without a plan has.
    pub fn none() -> Self {
        Self {
            source: PlanSource::Worktree,
            files: vec![],
        }
    }
}
