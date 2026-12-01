use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::task::task::Task;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveView {
    pub slug: String,
    pub phase: String,
}

impl From<Task> for RemoveView {
    fn from(removed: Task) -> Self {
        Self {
            slug: removed.slug.to_string(),
            phase: removed.phase.to_string(),
        }
    }
}

impl fmt::Display for RemoveView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "removed {}  [{}]", self.slug, self.phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_say_which_task_was_removed_from_which_phase() {
        let view = RemoveView {
            slug: "add-due-dates".to_string(),
            phase: "cancelled".to_string(),
        };

        assert_eq!(view.to_string(), "removed add-due-dates  [cancelled]\n");
    }
}
