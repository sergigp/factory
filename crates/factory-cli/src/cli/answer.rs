use super::error::CliError;
use factory_core::domain::question::question_id::QuestionId;
use factory_core::domain::services::question_answerer::{QuestionAnswerer, QuestionAnswererApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

/// What a human typed after the task: answers to questions by id
/// (`Q1=a`, `Q2=only on weekdays`) and, in any other argument, a comment.
pub fn run(
    answerer: &QuestionAnswerer,
    task: String,
    answers: Vec<String>,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    let (by_id, comments): (Vec<_>, Vec<_>) = answers.iter().map(|text| parse(text)).unzip();
    let by_id: Vec<(QuestionId, String)> = by_id.into_iter().flatten().collect();
    let comment = comments.into_iter().flatten().collect::<Vec<_>>().join(" ");
    let comment = (!comment.is_empty()).then_some(comment);
    Ok(answerer.answer(&slug, &by_id, comment)?.into())
}

/// An argument that starts with a question's id and `=` answers that
/// question. Anything else is a comment.
fn parse(text: &str) -> (Option<(QuestionId, String)>, Option<String>) {
    let answer = text
        .split_once('=')
        .and_then(|(id, answer)| Some((QuestionId::new(id).ok()?, answer.to_string())));
    match answer {
        Some(answer) => (Some(answer), None),
        None => (None, Some(text.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, finding, finding_repository, question, question_repository, slug,
        task_in, task_repository,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_question_repository::QuestionRepository;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_resume_a_task_in_its_phase_with_its_rounds_reset() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            needs_human: Some("round cap reached in building; gate failed: test".to_string()),
            failed_gates: 3,
            ..task_in(Phase::Building)
        };
        let tasks = task_repository(&dir, &[waiting]);
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            finding_repository(&dir, &[]),
            clock(),
        );
        let expected = Task {
            comment: Some("the fixture was stale, try again".to_string()),
            ..after(
                task_in(Phase::Building),
                "answered",
                Phase::Building,
                Phase::Building,
                Some("the fixture was stale, try again"),
            )
        };

        let response = run(
            &answerer,
            SLUG.to_string(),
            vec!["the fixture was stale, try again".to_string()],
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_answer_questions_by_id_and_resume_the_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let earlier = question("Q1", QuestionStatus::Defaulted);
        let questions = question_repository(
            &dir,
            &[
                earlier.clone(),
                question("Q2", QuestionStatus::Open),
                question("Q3", QuestionStatus::Open),
            ],
        );
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            questions.clone(),
            finding_repository(&dir, &[]),
            clock(),
        );
        let resumed = Task {
            comment: Some("and keep it small".to_string()),
            ..after(
                task_in(Phase::Planning),
                "answered",
                Phase::Planning,
                Phase::Planning,
                Some("Q2=b, Q3=warn = fine, but exit 0; and keep it small"),
            )
        };

        let response = run(
            &answerer,
            SLUG.to_string(),
            vec![
                "Q2=b".to_string(),
                "and keep".to_string(),
                "Q3= warn = fine, but exit 0 ".to_string(),
                "it small".to_string(),
            ],
        );

        assert_eq!(response, Ok(TaskView::from(resumed.clone())));
        assert_eq!(
            questions.list(&slug()).unwrap(),
            vec![
                earlier,
                Question {
                    answer: Some("b".to_string()),
                    ..question("Q2", QuestionStatus::Answered)
                },
                Question {
                    answer: Some("warn = fine, but exit 0".to_string()),
                    ..question("Q3", QuestionStatus::Answered)
                },
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
    }

    #[test]
    fn it_should_leave_unanswered_questions_to_the_recommendation() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let questions = question_repository(
            &dir,
            &[
                question("Q1", QuestionStatus::Open),
                question("Q2", QuestionStatus::Open),
            ],
        );
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            questions.clone(),
            finding_repository(&dir, &[]),
            clock(),
        );
        let resumed = Task {
            comment: Some("write the plan now".to_string()),
            ..after(
                task_in(Phase::Planning),
                "answered",
                Phase::Planning,
                Phase::Planning,
                Some("Q2=a, Q1 left to the recommendation; write the plan now"),
            )
        };

        let response = run(
            &answerer,
            SLUG.to_string(),
            vec!["Q2=a".to_string(), "write the plan now".to_string()],
        );

        assert_eq!(response, Ok(TaskView::from(resumed.clone())));
        assert_eq!(
            questions.list(&slug()).unwrap(),
            vec![
                question("Q1", QuestionStatus::Defaulted),
                Question {
                    answer: Some("a".to_string()),
                    ..question("Q2", QuestionStatus::Answered)
                },
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
    }

    #[test]
    fn it_should_fail_to_answer_a_question_that_cannot_be_answered() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let asked = vec![
            Question {
                answer: Some("a".to_string()),
                ..question("Q1", QuestionStatus::Answered)
            },
            question("Q2", QuestionStatus::Open),
        ];
        let questions = question_repository(&dir, &asked);
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            questions.clone(),
            finding_repository(&dir, &[]),
            clock(),
        );

        let responses = [
            vec!["Q2=a", "Q1=b"],
            vec!["Q2=a", "Q9=b"],
            vec!["Q2=a", "Q2= "],
        ]
        .map(|answers| {
            run(
                &answerer,
                SLUG.to_string(),
                answers.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    "Q1 is answered, so it cannot be answered again"
                )),
                Err(CliError::new("question 'Q9' not found")),
                Err(CliError::new("the answer to Q2 cannot be empty")),
            ]
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_questions()]);
    }

    #[test]
    fn it_should_fail_to_answer_if_task_is_not_waiting() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let asked = vec![question("Q1", QuestionStatus::Open)];
        let questions = question_repository(&dir, &asked);
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            questions.clone(),
            finding_repository(&dir, &[]),
            clock(),
        );

        let response = run(&answerer, SLUG.to_string(), vec!["Q1=a".to_string()]);

        assert_eq!(
            response,
            Err(CliError::new("task is not waiting on a human"))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_answer_while_findings_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            needs_human: Some("2 findings need a decision".to_string()),
            ..task_in(Phase::Verification)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );
        let answerer = QuestionAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings,
            clock(),
        );

        let response = run(&answerer, SLUG.to_string(), vec!["fix both".to_string()]);

        assert_eq!(
            response,
            Err(CliError::new(
                "F2, F3 wait(s) for a decision, not an answer: factory decide add-due-dates \
                 F2=<fix|leave|plan> F3=<fix|leave|plan>"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    fn waiting_on_questions() -> Task {
        Task {
            needs_human: Some("2 questions".to_string()),
            ..task_in(Phase::Planning)
        }
    }
}
