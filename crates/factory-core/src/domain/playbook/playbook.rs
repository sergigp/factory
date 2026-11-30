use std::path::PathBuf;

use super::playbook_name::PlaybookName;
use crate::domain::task::phase::Phase;

/// How one kind of project does the work of one phase: a markdown file of
/// instructions that the phase's agent follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playbook {
    pub name: PlaybookName,
    /// The phase the playbook says it is written for.
    pub phase: Phase,
    pub description: String,
    /// Where the instructions are, for the agent to read.
    pub path: PathBuf,
}

impl Playbook {
    pub fn is_for(&self, phase: Phase) -> bool {
        self.phase == phase
    }
}
