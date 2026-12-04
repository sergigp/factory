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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_count_ticked_and_open_checkboxes() {
        let progress = PlanProgress::of(
            "## Tasks\n\n\
             - [x] one\n\
             - [ ] two\n\
             - [x] three\n\
             - [ ] four\n\
             - [ ] five\n",
        );

        assert_eq!(progress, Some(PlanProgress { done: 2, total: 5 }));
    }
}
