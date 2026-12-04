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
        let boxes: Vec<bool> = task_list.lines().filter_map(checkbox).collect();
        (!boxes.is_empty()).then(|| Self {
            done: boxes.iter().filter(|done| **done).count(),
            total: boxes.len(),
        })
    }
}

/// Whether the line's checkbox is ticked; None for a line with no checkbox.
fn checkbox(line: &str) -> Option<bool> {
    let line = line.trim_start();
    let item = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))?;
    match item.get(..3)? {
        "[x]" | "[X]" => Some(true),
        "[ ]" => Some(false),
        _ => None,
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

    #[test]
    fn it_should_count_nested_and_starred_checkboxes() {
        let progress = PlanProgress::of("- [x] a\n  * [X] b\n  - [ ] c\n[x] d\n");

        assert_eq!(progress, Some(PlanProgress { done: 2, total: 3 }));
    }

    #[test]
    fn it_should_have_no_progress_without_checkboxes() {
        let progress = PlanProgress::of("## Tasks\n\n- write the code\n* test it\n");

        assert_eq!(progress, None);
    }
}
