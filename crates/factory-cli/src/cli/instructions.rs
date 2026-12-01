use std::fmt;

use serde::Serialize;

use super::error::CliError;
use factory_core::domain::services::phase_instructions::{PhaseInstructions, PhaseInstructionsApi};
use factory_core::domain::task::task_slug::TaskSlug;

/// What the agent of the task's current phase is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionsView {
    pub instructions: String,
}

pub fn run(instructions: &PhaseInstructions, task: String) -> Result<InstructionsView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(InstructionsView {
        instructions: instructions.find(&slug)?,
    })
}

impl fmt::Display for InstructionsView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.instructions.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, task_in, task_repository};
    use factory_core::domain::services::task_finder::TaskFinder;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_show_the_instructions_of_every_phase_an_agent_works_in() {
        let dir = TestFactoryDir::new();
        let phases = [
            Phase::Planning,
            Phase::Building,
            Phase::Verification,
            Phase::Publishing,
        ];

        let openings: Vec<String> = phases
            .into_iter()
            .map(|phase| {
                let building = Task {
                    worktree_path: Some("/worktrees/add-due-dates".to_string()),
                    ..task_in(phase)
                };
                let instructions =
                    PhaseInstructions::new(TaskFinder::new(task_repository(&dir, &[building])));
                let view = run(&instructions, SLUG.to_string()).unwrap();
                view.instructions
                    .lines()
                    .take(6)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();

        assert_eq!(
            openings,
            vec![
                opening("planning", "# Factory: planning"),
                opening("building", "# Factory: building"),
                opening("verification", "# Factory: verification"),
                opening("publishing", "# Factory: publishing"),
            ]
        );
    }

    #[test]
    fn it_should_fail_to_show_instructions_if_no_agent_works_in_the_phase() {
        let dir = TestFactoryDir::new();
        let instructions = PhaseInstructions::new(TaskFinder::new(task_repository(
            &dir,
            &[task_in(Phase::ReadyToBuild)],
        )));

        assert_eq!(
            run(&instructions, SLUG.to_string()),
            Err(CliError::new(
                "no-agent-works",
                "no agent works in ready-to-build: there is nothing to run"
            ))
        );
    }

    fn opening(phase: &str, title: &str) -> String {
        format!(
            "You do the {phase} phase of the factory task `add-due-dates`. Nobody is present: \
             never ask anything in the conversation and never stop to wait for an answer. \
             Follow the instructions below exactly, and end by reporting the outcome to \
             the factory.\n\nTask: add-due-dates\nWorktree: /worktrees/add-due-dates\n\n{title}"
        )
    }
}
