use std::fmt;

use serde::{Deserialize, Serialize};

use super::gate_view::GateCheckView;
use crate::domain::services::task_advancer::Advancement;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdvanceView {
    pub slug: String,
    pub from: String,
    pub to: String,
    pub moved: bool,
    pub blocked: Option<String>,
    /// Who makes the next move now: human, reviewer, agent, factory or
    /// nobody.
    pub waits_on: String,
    pub checks: Vec<GateCheckView>,
    /// The commands that are legal now, for whoever makes the next move.
    pub next_steps: Vec<String>,
}

impl From<Advancement> for AdvanceView {
    fn from(advancement: Advancement) -> Self {
        let task = advancement.task;
        Self {
            next_steps: task.next_steps(),
            waits_on: task.waits_on().to_string(),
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
                whose(&self.waits_on)
            )?;
        }
        self.next_steps
            .iter()
            .try_for_each(|step| writeln!(f, "  next:         {step}"))
    }
}

/// Who moves next, in words. After a move the commands listed belong to
/// the new phase, usually to someone other than whoever just reported.
fn whose(waits_on: &str) -> &'static str {
    match waits_on {
        "human" => "a human's",
        "reviewer" => "a reviewer's",
        "agent" => "the agent's that works this phase",
        "factory" => "the factory's",
        _ => "nobody's",
    }
}
