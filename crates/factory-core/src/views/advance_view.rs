use std::fmt;

use serde::{Deserialize, Serialize};

use super::gate_view::GateCheckView;
use super::next_step_view::next_step_commands;
use crate::domain::services::task_advancer::Advancement;
use crate::domain::task::next_mover::NextMover;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvanceView {
    pub slug: String,
    pub from: String,
    pub to: String,
    pub moved: bool,
    pub blocked: Option<String>,
    /// Who makes the next move now: human, agent, pull-request or nobody
    /// on the wire.
    pub waits_on: NextMover,
    pub checks: Vec<GateCheckView>,
    /// The commands that are legal now, for whoever makes the next move.
    pub next_steps: Vec<String>,
}

impl From<Advancement> for AdvanceView {
    fn from(advancement: Advancement) -> Self {
        let task = advancement.task;
        Self {
            next_steps: next_step_commands(&task.next_steps()),
            waits_on: task.next_mover(),
            slug: task.slug.to_string(),
            from: advancement.from.to_string(),
            to: task.phase.to_string(),
            moved: advancement.from != task.phase,
            blocked: task.blocked,
            checks: advancement
                .gate
                .checks
                .into_iter()
                .map(GateCheckView::from)
                .collect(),
        }
    }
}

impl fmt::Display for AdvanceView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.moved {
            writeln!(f, "{}  [{}] -> [{}]", self.slug, self.from, self.to)?;
        } else {
            writeln!(f, "{}  stays in [{}]: gate failed", self.slug, self.from)?;
        }
        self.checks.iter().try_for_each(|check| check.fmt(f))?;
        if let Some(reason) = &self.blocked {
            writeln!(f, "  blocked:      {reason}")?;
        }
        if self.moved {
            writeln!(
                f,
                "  now:          in {}, the next move is {}",
                self.to,
                whose(self.waits_on)
            )?;
        }
        self.next_steps
            .iter()
            .try_for_each(|step| writeln!(f, "  next:         {step}"))
    }
}

/// Who moves next, in words. After a move the commands listed belong to
/// the new phase, usually to someone other than whoever just reported.
fn whose(waits_on: NextMover) -> &'static str {
    match waits_on {
        NextMover::Human => "a human's",
        NextMover::Agent => "the agent's that works this phase",
        NextMover::PullRequest => "the pull request's",
        NextMover::Nobody => "nobody's",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_a_move_and_who_moves_next() {
        let view = AdvanceView {
            checks: vec![check("build", true, "cargo build")],
            ..advance("building", "verification", NextMover::Agent)
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [building] -> [verification]\n\
             \x20 pass  build\n\
             \x20 now:          in verification, the next move is the agent's that works this phase\n\
             \x20 next:         factory report add-due-dates done\n"
        );
    }

    #[test]
    fn it_should_show_why_a_task_stayed_if_the_gate_failed() {
        let view = AdvanceView {
            checks: vec![
                check("build", true, "cargo build"),
                check("test", false, "`cargo test` failed:\n1 failed\n2 passed"),
            ],
            ..advance("building", "building", NextMover::Agent)
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  stays in [building]: gate failed\n\
             \x20 pass  build\n\
             \x20 FAIL  test\n\
             \x20       `cargo test` failed:\n\
             \x20       1 failed\n\
             \x20       2 passed\n\
             \x20 next:         factory report add-due-dates done\n"
        );
    }

    #[test]
    fn it_should_show_why_a_task_that_moved_is_blocked() {
        let view = AdvanceView {
            blocked: Some("the round cap is reached".to_string()),
            next_steps: vec![],
            ..advance("verification", "building", NextMover::Human)
        };

        assert_eq!(
            view.to_string(),
            "add-due-dates  [verification] -> [building]\n\
             \x20 blocked:      the round cap is reached\n\
             \x20 now:          in building, the next move is a human's\n"
        );
    }

    #[test]
    fn it_should_say_whose_move_is_next_for_everyone_who_can_move() {
        let nexts: Vec<String> = [
            NextMover::Human,
            NextMover::Agent,
            NextMover::PullRequest,
            NextMover::Nobody,
        ]
        .into_iter()
        .map(|waits_on| {
            AdvanceView {
                next_steps: vec![],
                ..advance("publishing", "review", waits_on)
            }
            .to_string()
        })
        .collect();

        assert_eq!(
            nexts,
            [
                "a human's",
                "the agent's that works this phase",
                "the pull request's",
                "nobody's",
            ]
            .map(|whose| format!(
                "add-due-dates  [publishing] -> [review]\n\
                 \x20 now:          in review, the next move is {whose}\n"
            ))
        );
    }

    fn advance(from: &str, to: &str, waits_on: NextMover) -> AdvanceView {
        AdvanceView {
            slug: "add-due-dates".to_string(),
            from: from.to_string(),
            to: to.to_string(),
            moved: from != to,
            blocked: None,
            waits_on,
            checks: vec![],
            next_steps: vec!["factory report add-due-dates done".to_string()],
        }
    }

    fn check(name: &str, passed: bool, detail: &str) -> GateCheckView {
        GateCheckView {
            name: name.to_string(),
            passed,
            detail: detail.to_string(),
        }
    }
}
