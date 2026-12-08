use super::FindingArgs;
use super::client::Client;
use super::error::CliError;
use factory_core::api::command::{Command, FindingInput};
use factory_core::views::finding_view::FindingView;

pub fn run(client: &Client, task: String, args: FindingArgs) -> Result<FindingView, CliError> {
    let finding = FindingInput {
        severity: args.severity,
        category: args.category,
        location: args.location,
        summary: args.summary,
        status: args.status,
        risk: args.risk,
        recommendation: args.recommendation,
    };
    client.execute(Command::FindingAdd { task, finding })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, client, finding, finding_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::finding::finding::Finding;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::file_finding_repository::FindingRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_record_a_finding_with_the_next_id() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let existing = finding("F1", FindingStatus::Fixed);
        let findings = finding_repository(&dir, std::slice::from_ref(&existing));
        let expected = Finding {
            asked_human: true,
            ..finding("F2", FindingStatus::NeedsDecision)
        };

        let response = run(&client(&dir), SLUG.to_string(), needing_a_decision());

        assert_eq!(response, Ok(FindingView::from(expected.clone())));
        assert_eq!(findings.list(&slug()).unwrap(), vec![existing, expected]);
    }

    #[test]
    fn it_should_record_a_finding_that_needs_no_decision() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(&dir, &[]);
        let args = FindingArgs {
            status: "fixed".to_string(),
            risk: None,
            recommendation: None,
            ..needing_a_decision()
        };
        let expected = Finding {
            risk: None,
            recommendation: None,
            ..finding("F1", FindingStatus::Fixed)
        };

        let response = run(&client(&dir), SLUG.to_string(), args);

        assert_eq!(response, Ok(FindingView::from(expected.clone())));
        assert_eq!(findings.list(&slug()).unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_record_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Building)]);
        let findings = finding_repository(&dir, &[]);

        let response = run(&client(&dir), SLUG.to_string(), needing_a_decision());

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::NotInVerification,
                "findings belong to verification or revise; the task is in building"
            ))
        );
        assert_eq!(findings.list(&slug()).unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_record_a_finding_the_factory_cannot_accept() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(&dir, &[]);
        let rejected = [
            FindingArgs {
                risk: None,
                ..needing_a_decision()
            },
            FindingArgs {
                recommendation: None,
                ..needing_a_decision()
            },
            FindingArgs {
                status: "to-fix".to_string(),
                ..needing_a_decision()
            },
            FindingArgs {
                summary: "  ".to_string(),
                ..needing_a_decision()
            },
            FindingArgs {
                location: String::new(),
                ..needing_a_decision()
            },
        ];

        let responses: Vec<Result<FindingView, CliError>> = rejected
            .into_iter()
            .map(|args| run(&client(&dir), SLUG.to_string(), args))
            .collect();

        let needs_assessment =
            "a finding that needs a decision must come with --risk and --recommendation";
        assert_eq!(
            responses,
            vec![
                Err(CliError::new(
                    ErrorCode::MissingAssessment,
                    needs_assessment
                )),
                Err(CliError::new(
                    ErrorCode::MissingAssessment,
                    needs_assessment
                )),
                Err(CliError::new(
                    ErrorCode::RecordedAsToFix,
                    "a finding cannot be recorded as to-fix: only a human's decision makes it so"
                )),
                Err(CliError::new(
                    ErrorCode::InvalidInput,
                    "a finding's summary cannot be empty"
                )),
                Err(CliError::new(
                    ErrorCode::InvalidInput,
                    "a finding's location cannot be empty"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_record_if_a_word_is_unknown() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        let args = FindingArgs {
            severity: "urgent".to_string(),
            ..needing_a_decision()
        };

        assert_eq!(
            run(&client(&dir), SLUG.to_string(), args),
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "unknown severity 'urgent'; expected one of: critical, high, medium, low"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_record_for_a_missing_task() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(&client(&dir), SLUG.to_string(), needing_a_decision()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
        );
    }

    /// The arguments that record `finding(_, FindingStatus::NeedsDecision)`.
    fn needing_a_decision() -> FindingArgs {
        FindingArgs {
            severity: "high".to_string(),
            category: "correctness".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: "needs-decision".to_string(),
            risk: Some("changes the error path".to_string()),
            recommendation: Some("fix".to_string()),
        }
    }
}
