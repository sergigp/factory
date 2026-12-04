/// A file of a task's plan, by its path relative to the plan folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFile {
    pub path: String,
    pub content: String,
}
