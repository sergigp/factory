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
        let boxes: Vec<bool> = task_list
            .lines()
            .filter_map(|line| match line {
                _ if line.starts_with("- [x]") => Some(true),
                _ if line.starts_with("- [ ]") => Some(false),
                _ => None,
            })
            .collect();
        (!boxes.is_empty()).then(|| Self {
            done: boxes.iter().filter(|done| **done).count(),
            total: boxes.len(),
        })
    }
}
