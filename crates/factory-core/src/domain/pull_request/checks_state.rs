use super::check_result::CheckResult;
use super::check_run::CheckRun;

/// The checks of a pull request's head commit, together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksState {
    Passed,
    Pending,
    /// The names of the checks that failed.
    Failed(Vec<String>),
}

impl ChecksState {
    /// Failed when any check failed, pending while any is pending, and
    /// passed otherwise, no checks at all included; each check's result
    /// as `CheckResult::of` reads it.
    pub fn of(checks: &[CheckRun]) -> Self {
        let failed: Vec<String> = (checks.iter())
            .filter(|check| CheckResult::of(check) == CheckResult::Failed)
            .map(|check| check.name.clone())
            .collect();
        let pending = (checks.iter()).any(|check| CheckResult::of(check) == CheckResult::Pending);
        match (failed.is_empty(), pending) {
            (false, _) => Self::Failed(failed),
            (true, true) => Self::Pending,
            (true, false) => Self::Passed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::pull_request::check_conclusion::CheckConclusion;
    use crate::domain::pull_request::check_status::CheckStatus;

    #[test]
    fn it_should_pass_without_checks() {
        assert_eq!(ChecksState::of(&[]), ChecksState::Passed);
    }

    #[test]
    fn it_should_pass_if_every_check_passed_or_was_skipped() {
        let checks = [
            completed("test", Some(CheckConclusion::Success)),
            completed("docs", Some(CheckConclusion::Skipped)),
            completed("fmt", Some(CheckConclusion::Neutral)),
            completed("stale", Some(CheckConclusion::Unknown)),
            completed("bare", None),
            check("silent", None, None),
        ];

        assert_eq!(ChecksState::of(&checks), ChecksState::Passed);
    }

    #[test]
    fn it_should_be_pending_while_a_check_runs_and_none_failed() {
        let checks = [
            completed("lint", Some(CheckConclusion::Success)),
            check("test", Some(CheckStatus::Pending), None),
        ];

        assert_eq!(ChecksState::of(&checks), ChecksState::Pending);
    }

    #[test]
    fn it_should_fail_with_every_failed_check_in_order() {
        let checks = [
            completed("deploy", Some(CheckConclusion::Failure)),
            check("test", Some(CheckStatus::Pending), None),
            check(
                "e2e",
                Some(CheckStatus::Pending),
                Some(CheckConclusion::Failure),
            ),
            completed("lint", Some(CheckConclusion::Success)),
        ];

        assert_eq!(
            ChecksState::of(&checks),
            ChecksState::Failed(vec!["deploy".to_string(), "e2e".to_string()])
        );
    }

    fn completed(name: &str, conclusion: Option<CheckConclusion>) -> CheckRun {
        check(name, Some(CheckStatus::Completed), conclusion)
    }

    fn check(
        name: &str,
        status: Option<CheckStatus>,
        conclusion: Option<CheckConclusion>,
    ) -> CheckRun {
        CheckRun {
            name: name.to_string(),
            status,
            conclusion,
        }
    }
}
