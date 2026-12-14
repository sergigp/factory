use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::finding_view::FindingListView;

pub fn run(client: &Client, task: String, ids: Vec<String>) -> Result<FindingListView, CliError> {
    client.execute(Command::FindingFixed { task, ids })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, client, finding, finding_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::file_finding_repository::FindingRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_mark_a_decided_fix_and_a_closed_plan_gap_as_fixed() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::ToFix),
                finding("F2", FindingStatus::ToFix),
                finding("F3", FindingStatus::PlanGap),
            ],
        );
        let expected = vec![
            finding("F1", FindingStatus::Fixed),
            finding("F2", FindingStatus::ToFix),
            finding("F3", FindingStatus::Fixed),
        ];

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1".to_string(), "F3".to_string()],
        );

        assert_eq!(
            response,
            Ok(FindingListView::new(&slug(), expected.clone()))
        );
        assert_eq!(findings.list(&slug()).unwrap(), expected);
    }

    #[test]
    fn it_should_fail_to_mark_fixed_what_no_human_decided_to_fix() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let recorded = vec![
            finding("F1", FindingStatus::ToFix),
            finding("F2", FindingStatus::NeedsDecision),
        ];
        let findings = finding_repository(&dir, &recorded);

        let responses = [vec!["F1", "F2"], vec!["F1", "F9"], vec!["F1", "two"]].map(|ids| {
            run(
                &client(&dir),
                SLUG.to_string(),
                ids.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    ErrorCode::NotToFix,
                    "F2 is needs-decision; only a finding a human decided to fix or amend, or a plan gap \
                     the plan now closes, can be marked fixed"
                )),
                Err(CliError::new(
                    ErrorCode::FindingNotFound,
                    "finding 'F9' not found"
                )),
                Err(CliError::new(
                    ErrorCode::InvalidInput,
                    "a finding id is F followed by its number, like F2: 'two'"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), recorded);
    }

    #[test]
    fn it_should_fail_to_mark_fixed_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Publishing)]);
        finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);

        assert_eq!(
            run(&client(&dir), SLUG.to_string(), vec!["F1".to_string()]),
            Err(CliError::new(
                ErrorCode::NotInVerification,
                "findings belong to verification or revise; the task is in publishing"
            ))
        );
    }
}
