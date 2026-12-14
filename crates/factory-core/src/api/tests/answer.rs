use crate::api::command::{Command, FindingDecision, QuestionAnswer};
use crate::api::error::ApiError;
use crate::api::reply::Reply;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::question::question::Question;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_repository::TaskRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    after, finding, finding_repository, question, question_repository, slug, task_in,
    task_repository,
};
use crate::views::task_view::TaskView;

use super::support::*;

#[test]
fn it_should_answer_a_blocked_task() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 question".to_string()),
        ..task_in(Phase::Planning)
    };
    let tasks = task_repository(&dir, &[waiting]);
    let questions = question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![QuestionAnswer {
            question: "Q1".to_string(),
            answer: "b".to_string(),
        }],
        decisions: vec![],
        comment: Some("and keep it small".to_string()),
    };
    let expected = Task {
        comment: Some("and keep it small".to_string()),
        ..after(
            task_in(Phase::Planning),
            "answered",
            Phase::Planning,
            Phase::Planning,
            Some("Q1=b; and keep it small"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        questions.list(&slug()).unwrap(),
        vec![Question {
            answer: Some("b".to_string()),
            ..question("Q1", QuestionStatus::Answered)
        }]
    );
}

#[test]
fn it_should_fail_to_answer_with_an_unknown_decision() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Verification)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F1".to_string(),
            decision: "maybe".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown decision 'maybe'; expected one of: fix, leave, plan, amend"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
}

#[test]
fn it_should_fail_to_decide_plan_on_a_finding_in_revise() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let needing = Finding {
        asked_human: true,
        ..finding("F3", FindingStatus::NeedsDecision)
    };
    let findings = finding_repository(&dir, std::slice::from_ref(&needing));
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F3".to_string(),
            decision: "plan".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::PlanNotAllowed,
            "a task in revise cannot go back to planning; decide fix or leave, or record a follow-up"
        ))
    );
    assert_eq!(
        (tasks.list().unwrap(), findings.list(&slug()).unwrap()),
        (vec![waiting], vec![needing])
    );
}

#[test]
fn it_should_refuse_an_unknown_decision_word_before_checking_the_task_is_blocked() {
    let dir = TestFactoryDir::new();
    let working = task_in(Phase::Verification);
    let tasks = task_repository(&dir, std::slice::from_ref(&working));
    finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F1".to_string(),
            decision: "maybe".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown decision 'maybe'; expected one of: fix, leave, plan, amend"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![working]);
}

#[test]
fn it_should_refuse_an_empty_answer_with_decisions_pending_while_findings_wait() {
    let dir = TestFactoryDir::new();
    let working = task_in(Phase::Verification);
    let tasks = task_repository(&dir, std::slice::from_ref(&working));
    finding_repository(&dir, &[finding("F2", FindingStatus::NeedsDecision)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![],
        comment: Some("looks fine".to_string()),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::DecisionsPending,
            "F2 wait(s) for a decision: factory answer add-due-dates F2=<fix|leave|plan|amend>"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![working]);
}

#[test]
fn it_should_amend_a_finding_and_resume_verification() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Verification)
    };
    let tasks = task_repository(&dir, &[waiting]);
    let findings = finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
    let expected = after(
        task_in(Phase::Verification),
        "answered",
        Phase::Verification,
        Phase::Verification,
        Some("F1=amend"),
    );

    let response = api(&dir).execute(&here(&dir), amend("F1"));

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        findings.list(&slug()).unwrap(),
        vec![finding("F1", FindingStatus::ToAmend)]
    );
}

#[test]
fn it_should_overrule_a_left_finding_with_amend() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);
    let expected = after(
        task_in(Phase::Verification),
        "decided",
        Phase::Verification,
        Phase::Verification,
        Some("F1=amend"),
    );

    let response = api(&dir).execute(&here(&dir), amend("F1"));

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        findings.list(&slug()).unwrap(),
        vec![finding("F1", FindingStatus::ToAmend)]
    );
}

#[test]
fn it_should_fail_to_decide_amend_on_a_finding_in_revise() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let needing = Finding {
        asked_human: true,
        ..finding("F3", FindingStatus::NeedsDecision)
    };
    let findings = finding_repository(&dir, std::slice::from_ref(&needing));

    let response = api(&dir).execute(&here(&dir), amend("F3"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::PlanNotAllowed,
            "a task in revise cannot amend its plan; decide fix or leave, or record a follow-up"
        ))
    );
    assert_eq!(
        (tasks.list().unwrap(), findings.list(&slug()).unwrap()),
        (vec![waiting], vec![needing])
    );
}

#[test]
fn it_should_fail_to_decide_amend_on_a_finding_already_to_amend() {
    let dir = TestFactoryDir::new();
    let working = task_in(Phase::Verification);
    let tasks = task_repository(&dir, std::slice::from_ref(&working));
    finding_repository(&dir, &[finding("F1", FindingStatus::ToAmend)]);

    let response = api(&dir).execute(&here(&dir), amend("F1"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NothingToDecide,
            "F1 is to-amend, so that decision changes nothing"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![working]);
}

fn amend(id: &str) -> Command {
    Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: id.to_string(),
            decision: "amend".to_string(),
        }],
        comment: None,
    }
}
