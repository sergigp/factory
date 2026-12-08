use serde::{Deserialize, Serialize};

use super::check_conclusion::CheckConclusion;
use super::check_run::CheckRun;
use super::check_status::CheckStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckResult {
    Passed,
    Failed,
    Pending,
    Skipped,
}

impl CheckResult {
    /// Failed once the check concludes a failure, even while GitHub still
    /// says it runs; else pending while it runs; else passed on success;
    /// else skipped: skipped, neutral, a conclusion the factory does not
    /// know, no conclusion once completed, or nothing said at all. Only a
    /// failed or pending check holds a pull request back.
    pub fn of(check: &CheckRun) -> Self {
        match (check.status, check.conclusion) {
            (_, Some(CheckConclusion::Failure)) => Self::Failed,
            (Some(CheckStatus::Pending), _) => Self::Pending,
            (_, Some(CheckConclusion::Success)) => Self::Passed,
            _ => Self::Skipped,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Pending => "pending",
            Self::Skipped => "skipped",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_read_a_completed_check_from_its_conclusion() {
        let results = [
            Some(CheckConclusion::Success),
            Some(CheckConclusion::Failure),
            Some(CheckConclusion::Skipped),
            Some(CheckConclusion::Neutral),
            Some(CheckConclusion::Unknown),
            None,
        ]
        .map(|conclusion| CheckResult::of(&check(Some(CheckStatus::Completed), conclusion)));

        assert_eq!(
            results,
            [
                CheckResult::Passed,
                CheckResult::Failed,
                CheckResult::Skipped,
                CheckResult::Skipped,
                CheckResult::Skipped,
                CheckResult::Skipped,
            ]
        );
    }

    #[test]
    fn it_should_read_a_running_check_as_pending_unless_it_already_failed() {
        let results = [
            None,
            Some(CheckConclusion::Success),
            Some(CheckConclusion::Unknown),
            Some(CheckConclusion::Failure),
        ]
        .map(|conclusion| CheckResult::of(&check(Some(CheckStatus::Pending), conclusion)));

        assert_eq!(
            results,
            [
                CheckResult::Pending,
                CheckResult::Pending,
                CheckResult::Pending,
                CheckResult::Failed,
            ]
        );
    }

    #[test]
    fn it_should_read_a_check_without_status_from_its_conclusion() {
        let results = [
            Some(CheckConclusion::Success),
            Some(CheckConclusion::Failure),
            Some(CheckConclusion::Unknown),
            None,
        ]
        .map(|conclusion| CheckResult::of(&check(None, conclusion)));

        assert_eq!(
            results,
            [
                CheckResult::Passed,
                CheckResult::Failed,
                CheckResult::Skipped,
                CheckResult::Skipped,
            ]
        );
    }

    fn check(status: Option<CheckStatus>, conclusion: Option<CheckConclusion>) -> CheckRun {
        CheckRun {
            name: "test".to_string(),
            status,
            conclusion,
        }
    }
}
