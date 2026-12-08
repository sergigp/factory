use crate::api::command::{Command, QuestionInput};
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::question::question::Question;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::task::phase::Phase;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{question, question_repository, slug, task_in, task_repository};
use crate::views::question_view::{QuestionListView, QuestionView};

use super::support::*;

#[test]
fn it_should_ask_a_question() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let questions = question_repository(&dir, &[]);
    let command = Command::QuestionAdd {
        task: task(),
        question: QuestionInput {
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            options: vec!["no-op, exit 0".to_string(), "error, exit 1".to_string()],
            recommendation: "a".to_string(),
        },
    };
    let expected = question("Q1", QuestionStatus::Open);

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Question(QuestionView::from(expected.clone())))
    );
    assert_eq!(questions.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_ask_a_question_in_revise() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let questions = question_repository(&dir, &[]);
    let command = Command::QuestionAdd {
        task: task(),
        question: QuestionInput {
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            options: vec!["no-op, exit 0".to_string(), "error, exit 1".to_string()],
            recommendation: "a".to_string(),
        },
    };
    let expected = Question {
        phase: Phase::Revise,
        ..question("Q1", QuestionStatus::Open)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Question(QuestionView::from(expected.clone())))
    );
    assert_eq!(questions.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_list_the_questions_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let asked = [
        question("Q1", QuestionStatus::Defaulted),
        question("Q2", QuestionStatus::Open),
    ];
    question_repository(&dir, &asked);
    let [_, open] = asked.clone();

    let all = api(&dir).query(
        &here(&dir),
        Query::QuestionList {
            task: task(),
            open: false,
        },
    );
    let only_open = api(&dir).query(
        &here(&dir),
        Query::QuestionList {
            task: task(),
            open: true,
        },
    );

    assert_eq!(
        (all, only_open),
        (
            Ok(Reply::Questions(QuestionListView::new(
                &slug(),
                asked.to_vec()
            ))),
            Ok(Reply::Questions(QuestionListView {
                slug: "add-due-dates".to_string(),
                open: 1,
                questions: vec![QuestionView::from(open)],
            }))
        )
    );
}
