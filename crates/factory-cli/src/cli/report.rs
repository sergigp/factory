use super::client::Client;
use super::error::CliError;
use factory_core::api::command::{Command, RiskInput};
use factory_core::views::task_view::TaskView;

/// Reports the outcome, with the risk an agent judged its pull request
/// carries.
pub fn run(
    client: &Client,
    task: String,
    outcome: String,
    reason: Option<String>,
    risk: RiskInput,
) -> Result<TaskView, CliError> {
    client.execute(Command::Report {
        task,
        outcome,
        reason,
        risk,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::history_details::HistoryDetails;
    use factory_core::domain::task::waiting_on::WaitingOn;

    /// Reports without any risk flag, as every phase but publishing does.
    fn run(
        client: &Client,
        task: String,
        outcome: String,
        reason: Option<String>,
    ) -> Result<TaskView, CliError> {
        super::run(client, task, outcome, reason, RiskInput::default())
    }
    use crate::cli::test_support::{
        SLUG, after, client, detailed, idle, question, question_repository, reported_in,
        reported_risk, task_in, task_repository,
    };
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::complexity::Complexity;
    use factory_core::domain::task::outcome::Outcome;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_summary::TaskSummary;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_send_the_risk_of_a_pull_request() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);

        let response = super::run(
            &client(&dir),
            SLUG.to_string(),
            "done".to_string(),
            None,
            RiskInput {
                complexity: Some("low".to_string()),
                complexity_reason: Some("a one-line fix".to_string()),
                deploy_steps: false,
                manual_rollback: false,
            },
        );

        let stored = tasks.list().unwrap()[0].reported.clone();
        assert_eq!(
            (
                response.map(|task| task.phase),
                stored.and_then(|report| report.risk)
            ),
            (
                Ok("publishing".to_string()),
                Some(reported_risk(Complexity::Low).risk)
            )
        );
    }

    #[test]
    fn it_should_record_the_outcome_of_a_phase() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let expected = after(
            reported_in(Phase::Building, Outcome::Done, None),
            "reported done",
            Phase::Building,
            Phase::Building,
            None,
        );

        let response = run(&client(&dir), SLUG.to_string(), "done".to_string(), None);

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_record_a_plan_gap_with_its_reason() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let expected = after(
            reported_in(
                Phase::Verification,
                Outcome::PlanGap,
                Some("no spec for overdue"),
            ),
            "reported plan-gap",
            Phase::Verification,
            Phase::Verification,
            Some("no spec for overdue"),
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "plan-gap".to_string(),
            Some("no spec for overdue".to_string()),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_pause_the_task_if_it_needs_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
        let expected = Task {
            blocked: Some("which date format?".to_string()),
            ..detailed(
                after(
                    task_in(Phase::Building),
                    "needs-human",
                    Phase::Building,
                    Phase::Building,
                    Some("which date format?"),
                ),
                HistoryDetails::Waiting {
                    on: WaitingOn::Questions,
                },
            )
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "needs-human".to_string(),
            Some("which date format?".to_string()),
        );

        assert_eq!(
            response,
            Ok(TaskView::from(TaskSummary {
                open_questions: 1,
                ..idle(expected.clone())
            }))
        );
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_drop_the_comment_of_an_earlier_resume_if_the_agent_needs_a_human() {
        let dir = TestFactoryDir::new();
        let resumed = Task {
            comment: Some("keep it small".to_string()),
            ..task_in(Phase::Building)
        };
        let tasks = task_repository(&dir, &[resumed]);
        let expected = Task {
            blocked: Some("which date format?".to_string()),
            ..detailed(
                after(
                    task_in(Phase::Building),
                    "needs-human",
                    Phase::Building,
                    Phase::Building,
                    Some("which date format?"),
                ),
                HistoryDetails::Waiting {
                    on: WaitingOn::Other,
                },
            )
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "needs-human".to_string(),
            Some("which date format?".to_string()),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_forget_an_outcome_nobody_acted_on_if_the_agent_then_needs_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
        let expected = Task {
            blocked: Some("the tests need a database".to_string()),
            ..detailed(
                after(
                    task_in(Phase::Building),
                    "needs-human",
                    Phase::Building,
                    Phase::Building,
                    Some("the tests need a database"),
                ),
                HistoryDetails::Waiting {
                    on: WaitingOn::Other,
                },
            )
        };

        run(
            &client(&dir),
            SLUG.to_string(),
            "needs-human".to_string(),
            Some("the tests need a database".to_string()),
        )
        .unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_report_needs_human_without_a_reason() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "needs-human".to_string(),
            None,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::MissingReason,
                "a needs-human report needs a reason; pass --reason"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_report_a_plan_gap_without_a_reason() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

        let responses = [
            run(
                &client(&dir),
                SLUG.to_string(),
                "plan-gap".to_string(),
                None,
            ),
            run(
                &client(&dir),
                SLUG.to_string(),
                "plan-gap".to_string(),
                Some("  ".to_string()),
            ),
        ];

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    ErrorCode::MissingReason,
                    "a plan-gap report needs a reason; pass --reason"
                )),
                Err(CliError::new(
                    ErrorCode::MissingReason,
                    "a plan-gap report needs a reason; pass --reason"
                ))
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_report_an_outcome_the_phase_does_not_have() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "plan-gap".to_string(),
            None,
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidOutcome,
                "outcome 'plan-gap' is not valid in planning"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
    }

    #[test]
    fn it_should_fail_to_report_needs_human_if_no_agent_works_in_the_phase() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Review)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "needs-human".to_string(),
            Some("stuck".to_string()),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidOutcome,
                "outcome 'needs-human' is not valid in review"
            ))
        );
    }

    #[test]
    fn it_should_fail_to_report_if_task_is_waiting_on_a_human() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("which date format?".to_string()),
            ..task_in(Phase::Building)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&waiting));

        let response = run(&client(&dir), SLUG.to_string(), "done".to_string(), None);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::Blocked,
                "task is blocked: which date format?"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    #[test]
    fn it_should_fail_to_report_an_unknown_outcome() {
        let dir = TestFactoryDir::new();

        assert_eq!(
            run(
                &client(&dir),
                SLUG.to_string(),
                "finished".to_string(),
                None
            ),
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "unknown outcome 'finished'; expected one of: done, plan-gap, needs-human"
            ))
        );
    }
}
