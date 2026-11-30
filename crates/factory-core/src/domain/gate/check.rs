use crate::domain::task::task_slug::TaskSlug;

const TASK: &str = "{task}";

/// A command the factory runs itself as part of a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub command: String,
}

impl Check {
    pub fn new(name: &str, command: &str) -> Self {
        Self {
            name: name.to_string(),
            command: command.to_string(),
        }
    }

    /// The check as it runs for one task: `{task}` becomes the task's slug,
    /// which also names its branch and, by convention, its plan.
    pub fn for_task(self, slug: &TaskSlug) -> Self {
        Self {
            command: self.command.replace(TASK, slug.as_str()),
            ..self
        }
    }
}
