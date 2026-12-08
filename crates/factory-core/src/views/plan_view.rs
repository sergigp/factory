use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::plan::Plan;
use crate::domain::task::plan_source::PlanSource;
use crate::domain::task::task_slug::TaskSlug;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanFileView {
    /// Relative to the task's plan path.
    pub path: String,
    pub content: String,
}

/// Where a plan read elsewhere than the worktree's plan folder was read,
/// relative to the repository root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSourceView {
    pub folder: String,
    /// Absent when read in the worktree.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub branch: Option<String>,
}

/// The files of a task's plan: as they are in its worktree now, or from
/// where `source` says once the change moved. Empty when the project does
/// not say where its plans go, or the task has no plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanView {
    pub slug: String,
    pub files: Vec<PlanFileView>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub source: Option<PlanSourceView>,
}

impl PlanView {
    pub fn new(slug: &TaskSlug, plan: Plan) -> Self {
        Self {
            slug: slug.to_string(),
            source: match plan.source {
                PlanSource::Worktree => None,
                PlanSource::Folder { folder, branch } => Some(PlanSourceView { folder, branch }),
            },
            files: plan
                .files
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_every_file_of_the_plan_under_its_path() {
        let view = PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![
                file("proposal.md", "# Add due dates\n\nWhy.\n\n"),
                file("tasks.md", "- [ ] 1.1 Parse the date"),
            ],
            source: None,
        };

        assert_eq!(
            view.to_string(),
            "== proposal.md ==\n\
             # Add due dates\n\
             \n\
             Why.\n\
             == tasks.md ==\n\
             - [ ] 1.1 Parse the date\n"
        );
    }

    #[test]
    fn it_should_say_a_task_has_no_plan() {
        let view = PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![],
            source: None,
        };

        assert_eq!(view.to_string(), "add-due-dates  no plan\n");
    }

    fn file(path: &str, content: &str) -> PlanFileView {
        PlanFileView {
            path: path.to_string(),
            content: content.to_string(),
        }
    }
}
