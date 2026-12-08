use std::sync::Arc;

use crate::api::command::{Command, RiskInput};
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::history_details::HistoryDetails;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::waiting_on::WaitingOn;
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, finding, finding_repository, question, question_repository, reported_in, task_in,
    task_repository,
};
use crate::views::task_view::TaskView;

use super::support::*;

#[test]
fn it_should_record_the_outcome_of_a_phase() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
    let command = Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk: RiskInput::default(),
    };
    let expected = after(
        reported_in(Phase::Building, Outcome::Done, None),
        "reported done",
        Phase::Building,
        Phase::Building,
        None,
    );

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_fail_to_report_a_risk_outside_publishing_and_revise() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
    let risk = risk_input(Some("low"), Some("a one-line fix"), false);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::RiskNotReportable,
            "complexity is reported only with done in publishing or revise; the task is in building"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
}

#[test]
fn it_should_fail_to_report_a_complexity_without_its_reason() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let risk = risk_input(Some("low"), Some("  "), false);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--complexity needs --complexity-reason"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Publishing)]);
}

#[test]
fn it_should_fail_to_report_risk_flags_without_a_complexity() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let risk = risk_input(None, None, true);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--complexity-reason, --deploy-steps and --manual-rollback go with --complexity"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Publishing)]);
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_questions() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("2 question(s)"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Questions
        })
    );
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_findings() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    question_repository(&dir, &[question("Q1", QuestionStatus::Answered)]);
    finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("1 finding(s) need a decision"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Findings
        })
    );
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_something_else() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("CI check 'lint' is red"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Other
        })
    );
}

#[test]
fn it_should_fail_to_report_needs_human_in_review() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
    let command = Command::Report {
        task: task(),
        outcome: "needs-human".to_string(),
        reason: Some("which format?".to_string()),
        risk: RiskInput::default(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidOutcome,
            "outcome 'needs-human' is not valid in review"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
}

fn needs_human(reason: &str) -> Command {
    Command::Report {
        task: task(),
        outcome: "needs-human".to_string(),
        reason: Some(reason.to_string()),
        risk: RiskInput::default(),
    }
}

fn latest_details(tasks: &Arc<FileTaskRepository>) -> Option<HistoryDetails> {
    tasks.list().unwrap()[0].history.last().unwrap().details
}
