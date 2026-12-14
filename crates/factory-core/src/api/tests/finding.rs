use crate::api::command::{Command, FindingInput};
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{finding, finding_repository, slug, task_in, task_repository};
use crate::views::finding_view::{FindingListView, FindingView};

use super::support::*;

#[test]
fn it_should_record_a_finding() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[]);
    let command = Command::FindingAdd {
        task: task(),
        finding: FindingInput {
            severity: "high".to_string(),
            category: "correctness".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: "needs-decision".to_string(),
            risk: Some("changes the error path".to_string()),
            recommendation: Some("fix".to_string()),
        },
    };
    let expected = Finding {
        asked_human: true,
        ..finding("F1", FindingStatus::NeedsDecision)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Finding(FindingView::from(expected.clone())))
    );
    assert_eq!(findings.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_record_a_finding_in_revise() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let earlier = vec![
        finding("F1", FindingStatus::Fixed),
        finding("F2", FindingStatus::Left),
    ];
    let findings = finding_repository(&dir, &earlier);
    let command = Command::FindingAdd {
        task: task(),
        finding: FindingInput {
            severity: "high".to_string(),
            category: "correctness".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: "needs-decision".to_string(),
            risk: Some("changes the error path".to_string()),
            recommendation: Some("fix".to_string()),
        },
    };
    let expected = Finding {
        asked_human: true,
        ..finding("F3", FindingStatus::NeedsDecision)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Finding(FindingView::from(expected.clone())))
    );
    assert_eq!(
        findings.list(&slug()).unwrap(),
        [earlier, vec![expected]].concat()
    );
}

#[test]
fn it_should_mark_findings_as_fixed() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);
    let command = Command::FindingFixed {
        task: task(),
        ids: vec!["F1".to_string()],
    };
    let expected = vec![finding("F1", FindingStatus::Fixed)];

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Findings(FindingListView::new(
            &slug(),
            expected.clone()
        )))
    );
    assert_eq!(findings.list(&slug()).unwrap(), expected);
}

#[test]
fn it_should_mark_an_amended_finding_as_fixed() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[finding("F1", FindingStatus::ToAmend)]);
    let command = Command::FindingFixed {
        task: task(),
        ids: vec!["F1".to_string()],
    };
    let expected = vec![finding("F1", FindingStatus::Fixed)];

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Findings(FindingListView::new(
            &slug(),
            expected.clone()
        )))
    );
    assert_eq!(findings.list(&slug()).unwrap(), expected);
}

#[test]
fn it_should_fail_to_record_a_finding_as_to_amend() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[]);
    let command = Command::FindingAdd {
        task: task(),
        finding: FindingInput {
            severity: "high".to_string(),
            category: "plan".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "the plan names another flag".to_string(),
            status: "to-amend".to_string(),
            risk: None,
            recommendation: None,
        },
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::RecordedAsToFix,
            "a finding cannot be recorded as to-amend: only a human's decision makes it so"
        ))
    );
    assert_eq!(findings.list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_list_the_findings_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let found = vec![finding("F1", FindingStatus::NeedsDecision)];
    finding_repository(&dir, &found);

    let listed = api(&dir).query(
        &here(&dir),
        Query::FindingList {
            task: task(),
            markdown: false,
        },
    );
    let report = api(&dir).query(
        &here(&dir),
        Query::FindingList {
            task: task(),
            markdown: true,
        },
    );

    assert_eq!(
        (listed, report),
        (
            Ok(Reply::Findings(FindingListView::new(
                &slug(),
                found.clone()
            ))),
            Ok(Reply::Findings(
                FindingListView::new(&slug(), found).as_markdown()
            ))
        )
    );
}
