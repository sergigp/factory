use std::fmt;

use serde::{Deserialize, Serialize};

use super::outcome::Outcome;

/// Where a task is. A task is in exactly one phase at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Backlog,
    Planning,
    ReadyForDevelopment,
    Building,
    Verification,
    Publishing,
    ReadyToReview,
    Merged,
    Deployed,
    Cancelled,
}

impl Phase {
    /// Every phase in the order a task goes through them, with cancelled,
    /// which is outside the sequence, last.
    pub const ALL: [Phase; 10] = [
        Phase::Backlog,
        Phase::Planning,
        Phase::ReadyForDevelopment,
        Phase::Building,
        Phase::Verification,
        Phase::Publishing,
        Phase::ReadyToReview,
        Phase::Merged,
        Phase::Deployed,
        Phase::Cancelled,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Backlog => "backlog",
            Phase::Planning => "planning",
            Phase::ReadyForDevelopment => "ready-for-development",
            Phase::Building => "building",
            Phase::Verification => "verification",
            Phase::Publishing => "publishing",
            Phase::ReadyToReview => "ready-to-review",
            Phase::Merged => "merged",
            Phase::Deployed => "deployed",
            Phase::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> Option<Phase> {
        Phase::ALL.into_iter().find(|phase| phase.as_str() == value)
    }

    /// The transition table for reported outcomes. `None` means the outcome
    /// is not valid in this phase. Human decisions (start, approve, feedback,
    /// cancel) are transitions on the task itself.
    pub fn after(self, outcome: Outcome) -> Option<Phase> {
        match (self, outcome) {
            (Phase::Planning, Outcome::Done) => Some(Phase::ReadyForDevelopment),
            (Phase::Building, Outcome::Done) => Some(Phase::Verification),
            (Phase::Building, Outcome::PlanGap) => Some(Phase::Planning),
            (Phase::Verification, Outcome::Done) => Some(Phase::Publishing),
            (Phase::Verification, Outcome::PlanGap) => Some(Phase::Planning),
            (Phase::Publishing, Outcome::Done) => Some(Phase::ReadyToReview),
            (Phase::ReadyToReview, Outcome::ReviewApproved) => Some(Phase::Merged),
            (Phase::ReadyToReview, Outcome::ChangesRequested) => Some(Phase::Building),
            (Phase::Merged, Outcome::DeployDetected) => Some(Phase::Deployed),
            _ => None,
        }
    }

    /// How many times the gate may fail before the task needs a human.
    pub fn round_cap(self) -> Option<u32> {
        match self {
            Phase::Building | Phase::Verification => Some(2),
            Phase::Publishing => Some(1),
            _ => None,
        }
    }

    pub fn accepts_needs_human(self) -> bool {
        matches!(
            self,
            Phase::Planning | Phase::Building | Phase::Verification | Phase::Publishing
        )
    }

    /// Whether an agent does the phase's work, following the playbook the
    /// project declared for it.
    pub fn has_playbook(self) -> bool {
        matches!(
            self,
            Phase::Planning | Phase::Building | Phase::Verification | Phase::Publishing
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Phase::Deployed | Phase::Cancelled)
    }

    /// Whether a task in this phase has a worktree and branch.
    pub fn has_worktree(self) -> bool {
        !matches!(
            self,
            Phase::Backlog | Phase::Merged | Phase::Deployed | Phase::Cancelled
        )
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHASES: [Phase; 10] = [
        Phase::Backlog,
        Phase::Planning,
        Phase::ReadyForDevelopment,
        Phase::Building,
        Phase::Verification,
        Phase::Publishing,
        Phase::ReadyToReview,
        Phase::Merged,
        Phase::Deployed,
        Phase::Cancelled,
    ];

    #[test]
    fn it_should_allow_only_the_transitions_in_the_table() {
        let transitions: Vec<(Phase, Outcome, Phase)> = PHASES
            .iter()
            .flat_map(|phase| {
                Outcome::ALL
                    .iter()
                    .filter_map(|outcome| phase.after(*outcome).map(|to| (*phase, *outcome, to)))
            })
            .collect();

        assert_eq!(
            transitions,
            vec![
                (Phase::Planning, Outcome::Done, Phase::ReadyForDevelopment),
                (Phase::Building, Outcome::Done, Phase::Verification),
                (Phase::Building, Outcome::PlanGap, Phase::Planning),
                (Phase::Verification, Outcome::Done, Phase::Publishing),
                (Phase::Verification, Outcome::PlanGap, Phase::Planning),
                (Phase::Publishing, Outcome::Done, Phase::ReadyToReview),
                (Phase::ReadyToReview, Outcome::ReviewApproved, Phase::Merged),
                (
                    Phase::ReadyToReview,
                    Outcome::ChangesRequested,
                    Phase::Building
                ),
                (Phase::Merged, Outcome::DeployDetected, Phase::Deployed),
            ]
        );
    }

    #[test]
    fn it_should_cap_rounds_only_in_autonomous_phases() {
        let caps: Vec<(Phase, u32)> = PHASES
            .iter()
            .filter_map(|phase| phase.round_cap().map(|cap| (*phase, cap)))
            .collect();

        assert_eq!(
            caps,
            vec![
                (Phase::Building, 2),
                (Phase::Verification, 2),
                (Phase::Publishing, 1)
            ]
        );
    }
}
