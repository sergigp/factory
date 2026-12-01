use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::shared::text_files::TextFile;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanFileView {
    /// Relative to the task's plan path.
    pub path: String,
    pub content: String,
}

/// The files of a task's plan, as they are in its worktree now. Empty when
/// the project does not say where its plans go, or the task has no
/// worktree or no plan yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanView {
    pub slug: String,
    pub files: Vec<PlanFileView>,
}

impl PlanView {
    pub fn new(slug: &TaskSlug, files: Vec<TextFile>) -> Self {
        Self {
            slug: slug.to_string(),
            files: files
                .into_iter()
                .map(|file| PlanFileView {
                    path: file.path,
                    content: file.content,
                })
                .collect(),
        }
    }
}

impl fmt::Display for PlanView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.files.is_empty() {
            return writeln!(f, "{}  no plan", self.slug);
        }
        self.files.iter().try_for_each(|file| {
            writeln!(f, "== {} ==", file.path)?;
            writeln!(f, "{}", file.content.trim_end())
        })
    }
}
