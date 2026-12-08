use std::path::PathBuf;

/// An agent's session a run drives, named by its log: a task's slug may
/// repeat across projects, its session's log does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionAtWork {
    pub log: PathBuf,
}
