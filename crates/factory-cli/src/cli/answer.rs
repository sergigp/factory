use super::error::CliError;
use factory_core::domain::finding::decision::Decision;
use factory_core::domain::finding::finding_id::FindingId;
use factory_core::domain::question::question_id::QuestionId;
use factory_core::domain::services::task_answerer::{TaskAnswerer, TaskAnswererApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

/// One argument a human typed after the task.
enum Said {
    Answer(QuestionId, String),
    Decision(FindingId, Decision),
    Comment(String),
}

/// What a human typed after the task: answers to questions by id (`Q1=a`,
/// `Q2=only on weekdays`), decisions on findings by id (`F2=fix`,
/// `F3=leave`, `F4=plan`) and, in any other argument, a comment.
pub fn run(
    answerer: &TaskAnswerer,
    lister: &TaskLister,
    task: String,
    said: Vec<String>,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    let said = said
        .iter()
        .map(|text| parse(text))
        .collect::<Result<Vec<Said>, CliError>>()?;
    let answers: Vec<(QuestionId, String)> = said.iter().filter_map(Said::answer).collect();
    let decisions: Vec<(FindingId, Decision)> = said.iter().filter_map(Said::decision).collect();
    let comment = said
        .iter()
        .filter_map(Said::comment)
        .collect::<Vec<_>>()
        .join(" ");
    let comment = (!comment.is_empty()).then_some(comment);
    let task = answerer.answer(&slug, &answers, &decisions, comment)?;
    Ok(lister.summarise(task)?.into())
}

impl Said {
    fn answer(&self) -> Option<(QuestionId, String)> {
        match self {
            Said::Answer(id, answer) => Some((*id, answer.clone())),
            _ => None,
        }
    }

    fn decision(&self) -> Option<(FindingId, Decision)> {
        match self {
            Said::Decision(id, decision) => Some((*id, *decision)),
            _ => None,
        }
    }

    fn comment(&self) -> Option<String> {
        match self {
            Said::Comment(text) => Some(text.clone()),
            _ => None,
        }
    }
}

/// An argument that starts with a question's id and `=` answers that
/// question. One that starts with a finding's id and `=` decides that
/// finding, and must then name a decision. Anything else is a comment.
fn parse(text: &str) -> Result<Said, CliError> {
    let Some((id, value)) = text.split_once('=') else {
        return Ok(Said::Comment(text.to_string()));
    };
    if let Ok(question) = QuestionId::new(id) {
        return Ok(Said::Answer(question, value.to_string()));
    }
    Ok(match FindingId::new(id) {
        Ok(finding) => Said::Decision(finding, Decision::parse(value)?),
        Err(_) => Said::Comment(text.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, after, clock, finding, finding_repository, idle, question, question_repository, slug,
        task_in, task_lister, task_repository,
    };
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_summary::TaskSummary;
    use factory_core::infrastructure::repositories::file_finding_repository::FindingRepository;
    use factory_core::infrastructure::repositories::file_question_repository::QuestionRepository;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_resume_a_task_in_its_phase_with_its_rounds_reset() {
        let dir = TestFactoryDir::new();
        let waiting = Task {
            blocked: Some("round cap reached in building; gate failed: test".to_string()),
            failed_gates: 3,
            ..task_in(Phase::Building)
        };
        let tasks = task_repository(&dir, &[waiting]);
        let answerer = TaskAnswerer::new(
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
            &task_lister(&dir, &[]),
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
        let answerer = TaskAnswerer::new(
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
            &task_lister(&dir, &[]),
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
        let answerer = TaskAnswerer::new(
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
            &task_lister(&dir, &[]),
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
        let answerer = TaskAnswerer::new(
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
                &task_lister(&dir, &[]),
                SLUG.to_string(),
                answers.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    "question-not-open",
                    "Q1 is answered, so it cannot be answered again"
                )),
                Err(CliError::new(
                    "question-not-found",
                    "question 'Q9' not found"
                )),
                Err(CliError::new(
                    "invalid-input",
                    "the answer to Q2 cannot be empty"
                )),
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
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            questions.clone(),
            finding_repository(&dir, &[]),
            clock(),
        );

        let response = run(
            &answerer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            vec!["Q1=a".to_string()],
        );

        assert_eq!(
            response,
            Err(CliError::new("not-blocked", "task is not blocked"))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_answer_while_findings_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings,
            clock(),
        );

        let response = run(
            &answerer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            vec!["fix both".to_string()],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "decisions-pending",
                "F2, F3 wait(s) for a decision: factory answer add-due-dates \
                 F2=<fix|leave|plan> F3=<fix|leave|plan>"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_decide_the_findings_and_resume_the_task() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings.clone(),
            clock(),
        );
        let resumed = Task {
            comment: Some("keep the fix small".to_string()),
            ..after(
                task_in(Phase::Verification),
                "answered",
                Phase::Verification,
                Phase::Verification,
                Some("F2=fix, F3=leave; keep the fix small"),
            )
        };

        let response = run(
            &answerer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            vec![
                "F2=fix".to_string(),
                "keep the fix".to_string(),
                "F3=leave".to_string(),
                "small".to_string(),
            ],
        );

        assert_eq!(response, Ok(TaskView::from(resumed.clone())));
        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::ToFix),
                finding("F3", FindingStatus::Left),
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
    }

    #[test]
    fn it_should_keep_the_task_blocked_if_a_finding_is_still_undecided() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::NeedsDecision),
                finding("F2", FindingStatus::NeedsDecision),
            ],
        );
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings.clone(),
            clock(),
        );
        let waiting = after(
            waiting_on_decisions(),
            "decided",
            Phase::Verification,
            Phase::Verification,
            Some("F1=leave"),
        );

        let response = run(
            &answerer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            vec!["F1=leave".to_string()],
        );

        assert_eq!(
            response,
            Ok(TaskView::from(TaskSummary {
                findings_awaiting_decision: 1,
                ..idle(waiting.clone())
            }))
        );
        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![
                finding("F1", FindingStatus::Left),
                finding("F2", FindingStatus::NeedsDecision),
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    #[test]
    fn it_should_let_a_human_overrule_what_the_agent_left_on_a_task_that_is_not_blocked() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Left),
                finding("F2", FindingStatus::Left),
            ],
        );
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings.clone(),
            clock(),
        );

        run(
            &answerer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            vec!["F1=fix".to_string(), "F2=plan".to_string()],
        )
        .unwrap();

        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![
                finding("F1", FindingStatus::ToFix),
                finding("F2", FindingStatus::PlanGap),
            ]
        );
        assert_eq!(
            tasks.list().unwrap(),
            vec![after(
                task_in(Phase::Verification),
                "decided",
                Phase::Verification,
                Phase::Verification,
                Some("F1=fix, F2=plan"),
            )]
        );
    }

    #[test]
    fn it_should_fail_to_decide_what_cannot_be_decided() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let recorded = vec![
            finding("F1", FindingStatus::NeedsDecision),
            finding("F2", FindingStatus::Fixed),
            finding("F3", FindingStatus::Left),
        ];
        let findings = finding_repository(&dir, &recorded);
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings.clone(),
            clock(),
        );

        let responses = [
            vec!["F1=fix", "F2=leave"],
            vec!["F1=fix", "F9=fix"],
            vec!["F1=fix", "F3=leave"],
            vec!["F1=fix", "F1=maybe"],
        ]
        .map(|said| {
            run(
                &answerer,
                &task_lister(&dir, &[]),
                SLUG.to_string(),
                said.into_iter().map(String::from).collect(),
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    "nothing-to-decide",
                    "F2 is fixed, so that decision changes nothing"
                )),
                Err(CliError::new("finding-not-found", "finding 'F9' not found")),
                Err(CliError::new(
                    "nothing-to-decide",
                    "F3 is left, so that decision changes nothing"
                )),
                Err(CliError::new(
                    "invalid-input",
                    "unknown decision 'maybe'; expected one of: fix, leave, plan"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), recorded);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_fail_to_decide_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
        let answerer = TaskAnswerer::new(
            tasks.clone(),
            question_repository(&dir, &[]),
            findings,
            clock(),
        );

        assert_eq!(
            run(
                &answerer,
                &task_lister(&dir, &[]),
                SLUG.to_string(),
                vec!["F1=fix".to_string()]
            ),
            Err(CliError::new(
                "not-in-verification",
                "findings belong to verification; the task is in publishing"
            ))
        );
    }

    fn waiting_on_decisions() -> Task {
        Task {
            blocked: Some("2 findings need a decision".to_string()),
            failed_gates: 1,
            ..task_in(Phase::Verification)
        }
    }

    fn waiting_on_questions() -> Task {
        Task {
            blocked: Some("2 questions".to_string()),
            ..task_in(Phase::Planning)
        }
    }
}
