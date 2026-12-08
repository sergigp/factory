use std::fmt;

use serde::{Deserialize, Serialize};

use super::outcome::Outcome;

/// Where a task is. A task is in exactly one phase at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Backlog,
    Planning,
    /// Tasks saved before the rename say `ready-for-development`.
    #[serde(alias = "ready-for-development")]
    ReadyToBuild,
    Building,
    Verification,
    Publishing,
    /// Tasks saved before review existed say `published`.
    #[serde(alias = "published")]
    Review,
    Revise,
    Merging,
    Closed,
    Cancelled,
}

impl Phase {
    /// Every phase in the order a task goes through them, with cancelled,
    /// which is outside the sequence, last.
    pub const ALL: [Phase; 11] = [
        Phase::Backlog,
        Phase::Planning,
        Phase::ReadyToBuild,
        Phase::Building,
        Phase::Verification,
        Phase::Publishing,
        Phase::Review,
        Phase::Revise,
        Phase::Merging,
        Phase::Closed,
        Phase::Cancelled,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Backlog => "backlog",
            Phase::Planning => "planning",
            Phase::ReadyToBuild => "ready-to-build",
            Phase::Building => "building",
            Phase::Verification => "verification",
            Phase::Publishing => "publishing",
            Phase::Review => "review",
            Phase::Revise => "revise",
            Phase::Merging => "merging",
            Phase::Closed => "closed",
            Phase::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> Option<Phase> {
        Phase::ALL.into_iter().find(|phase| phase.as_str() == value)
    }

    /// The transition table for reported outcomes. `None` means the outcome
    /// is not valid in this phase. Human decisions (plan, build, feedback,
    /// close, cancel) are transitions on the task itself.
    pub fn after(self, outcome: Outcome) -> Option<Phase> {
        match (self, outcome) {
            (Phase::Planning, Outcome::Done) => Some(Phase::ReadyToBuild),
            (Phase::Building, Outcome::Done) => Some(Phase::Verification),
            (Phase::Building, Outcome::PlanGap) => Some(Phase::Planning),
            (Phase::Verification, Outcome::Done) => Some(Phase::Publishing),
            (Phase::Verification, Outcome::PlanGap) => Some(Phase::Planning),
            (Phase::Publishing, Outcome::Done) => Some(Phase::Review),
            (Phase::Revise, Outcome::Done) => Some(Phase::Review),
            _ => None,
        }
    }

    /// How many times the gate may fail, or the phase's agent may end
    /// without an outcome, before the task is blocked.
    pub fn round_cap(self) -> Option<u32> {
        match self {
            Phase::Planning | Phase::Building | Phase::Verification | Phase::Revise => Some(2),
            Phase::Publishing => Some(1),
            _ => None,
        }
    }

    pub fn accepts_needs_human(self) -> bool {
        matches!(
            self,
            Phase::Planning
                | Phase::Building
                | Phase::Verification
                | Phase::Publishing
                | Phase::Revise
        )
    }

    /// Whether an agent does the phase's work, following the playbook the
    /// project declared for it.
    pub fn has_playbook(self) -> bool {
        matches!(
            self,
            Phase::Planning
                | Phase::Building
                | Phase::Verification
                | Phase::Publishing
                | Phase::Revise
        )
    }

    /// Whether an agent reports the pull request's risk with `done`.
    pub fn reports_risk(self) -> bool {
        matches!(self, Phase::Publishing | Phase::Revise)
    }

    /// Whether the factory watches the task's pull request.
    pub fn watches_pull_request(self) -> bool {
        matches!(self, Phase::Review | Phase::Merging)
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Phase::Closed | Phase::Cancelled)
    }

    /// Whether the phase is part of a review round, capped by the
    /// project's `review.max_rounds`.
    pub fn counts_review_rounds(self) -> bool {
        matches!(self, Phase::Review | Phase::Revise)
    }

    /// Whether a task in this phase has a worktree and branch.
    pub fn has_worktree(self) -> bool {
        !matches!(self, Phase::Backlog | Phase::Closed | Phase::Cancelled)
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

    #[test]
    fn it_should_allow_only_the_transitions_in_the_table() {
        let transitions: Vec<(Phase, Outcome, Phase)> = Phase::ALL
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
                (Phase::Planning, Outcome::Done, Phase::ReadyToBuild),
                (Phase::Building, Outcome::Done, Phase::Verification),
                (Phase::Building, Outcome::PlanGap, Phase::Planning),
                (Phase::Verification, Outcome::Done, Phase::Publishing),
                (Phase::Verification, Outcome::PlanGap, Phase::Planning),
                (Phase::Publishing, Outcome::Done, Phase::Review),
                (Phase::Revise, Outcome::Done, Phase::Review),
            ]
        );
    }

    #[test]
    fn it_should_cap_rounds_only_where_an_agent_works() {
        let caps: Vec<(Phase, u32)> = Phase::ALL
            .iter()
            .filter_map(|phase| phase.round_cap().map(|cap| (*phase, cap)))
            .collect();

        assert_eq!(
            caps,
            vec![
                (Phase::Planning, 2),
                (Phase::Building, 2),
                (Phase::Verification, 2),
                (Phase::Publishing, 1),
                (Phase::Revise, 2)
            ]
        );
    }
}
