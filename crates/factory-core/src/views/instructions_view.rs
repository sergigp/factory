use std::fmt;

use serde::{Deserialize, Serialize};

/// What the agent of the task's current phase is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstructionsView {
    pub instructions: String,
}

impl fmt::Display for InstructionsView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.instructions.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_the_instructions_ending_in_one_newline() {
        let views =
            ["# Building\n\nBuild it.\n\n\n", "# Building\n\nBuild it."].map(|instructions| {
                InstructionsView {
                    instructions: instructions.to_string(),
                }
                .to_string()
            });

        assert_eq!(
            views,
            ["# Building\n\nBuild it.\n", "# Building\n\nBuild it.\n"].map(String::from)
        );
    }
}
