/// The state of a task's OpenSpec change, as the factory observes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub valid: bool,
    pub validation_detail: String,
    pub tasks_total: u32,
    pub tasks_done: u32,
}

impl Change {
    pub fn all_tasks_ticked(&self) -> bool {
        self.tasks_total > 0 && self.tasks_done == self.tasks_total
    }
}
