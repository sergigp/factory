/// How many of a plan's checklist tasks are done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanProgress {
    pub done: usize,
    pub total: usize,
}

impl PlanProgress {
    /// Counts lines `- [ ]`, `- [x]`, `- [X]` (or `*`), after optional
    /// indentation. None when the list has no checkbox line.
    pub fn of(task_list: &str) -> Option<Self> {
        None
    }
}
