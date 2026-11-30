use crate::domain::task::task_slug::TaskSlug;

/// The checkout a task is worked on in. Its branch is named after the task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub slug: TaskSlug,
    pub base_branch: String,
}

impl Worktree {
    pub fn for_task(slug: &TaskSlug, base_branch: &str) -> Self {
        Self {
            slug: slug.clone(),
            base_branch: base_branch.to_string(),
        }
    }
}
