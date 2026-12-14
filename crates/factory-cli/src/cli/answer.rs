use std::path::PathBuf;

use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::fzf_picker::Choice;
use super::image_file::ImageFile;
use super::outcome_line::name_of;
use factory_core::api::command::{Command, FindingDecision, QuestionAnswer};
use factory_core::api::query::Query;
use factory_core::domain::finding::finding_id::FindingId;
use factory_core::domain::question::question_id::QuestionId;
use factory_core::views::finding_view::FindingListView;
use factory_core::views::question_view::QuestionListView;
use factory_core::views::task_view::TaskView;

/// One argument a human typed after the task.
enum Said {
    Answer(QuestionAnswer),
    Decision(FindingDecision),
    Comment(String),
}

/// What a human typed after the task: answers to questions by id (`Q1=a`,
/// `Q2=only on weekdays`), decisions on findings by id (`F2=fix`,
/// `F3=leave`, `F4=plan`, `F5=amend`) and, in any other argument, a comment. The
/// images are attached before the answer.
pub fn run(
    client: &Client,
    task: String,
    said: Vec<String>,
    images: Vec<PathBuf>,
) -> Result<TaskView, CliError> {
    let images = ImageFile::read_all(&images)?;
    ImageFile::attach_all(client, &task, images)?;
    let said: Vec<Said> = said.iter().map(|text| parse(text)).collect();
    let comment = said
        .iter()
        .filter_map(Said::comment)
        .collect::<Vec<_>>()
        .join(" ");
    client.execute(Command::Answer {
        task,
        answers: said.iter().filter_map(Said::answer).collect(),
        decisions: said.iter().filter_map(Said::decision).collect(),
        comment: (!comment.is_empty()).then_some(comment),
    })
}

/// The key of the entry that asks for the human's own words.
const OWN: &str = "-own";
/// The key of the recommendation of an open-ended question.
const RECOMMENDED: &str = "-recommended";
/// What a finding awaiting a decision can be decided.
const DECISIONS: [&str; 4] = ["fix", "leave", "plan", "amend"];

/// Asks every open question and undecided finding, then a comment: the
/// arguments `run` takes (`Q1=a`, `F2=fix`, comment). None when cancelled.
pub fn ask(
    client: &Client,
    console: &Console,
    task: &str,
) -> Result<Option<Vec<String>>, CliError> {
    let Some(picker) = &console.picker else {
        return Ok(None);
    };
    let questions: QuestionListView = client.query(Query::QuestionList {
        task: task.to_string(),
        open: true,
    })?;
    let findings: FindingListView = client.query(Query::FindingList {
        task: task.to_string(),
        markdown: false,
    })?;
    let mut said = Vec::new();
    for question in questions.questions.iter().filter(|q| q.status == "open") {
        let mut header = format!("{}  {}", question.id, question.question);
        if let Some(context) = &question.context {
            header.push_str(&format!("\nwhy: {context}"));
        }
        let choices = if question.options.is_empty() {
            vec![Choice {
                key: RECOMMENDED.to_string(),
                label: format!("{} (recommended)", question.recommendation),
            }]
        } else {
            let mut options: Vec<_> = question.options.iter().collect();
            options.sort_by_key(|option| option.key != question.recommendation);
            options
                .into_iter()
                .map(|option| Choice {
                    key: option.key.clone(),
                    label: format!(
                        "{}) {}{}",
                        option.key,
                        option.text,
                        if option.key == question.recommendation {
                            " (recommended)"
                        } else {
                            ""
                        }
                    ),
                })
                .collect()
        };
        let choices = [choices, vec![own_answer()]].concat();
        let Some(picked) = picker.pick(&header, &choices)? else {
            return Ok(None);
        };
        let answer = match picked.as_str() {
            OWN => match console.prompt.ask(&format!("{} answer: ", question.id))? {
                Some(text) if !text.trim().is_empty() => text,
                _ => return Ok(None),
            },
            RECOMMENDED => question.recommendation.clone(),
            key => key.to_string(),
        };
        said.push(format!("{}={answer}", question.id));
    }
    for finding in findings
        .findings
        .iter()
        .filter(|finding| finding.status == "needs-decision")
    {
        let mut header = format!("{}  {}", finding.id, finding.summary);
        if let Some(risk) = &finding.risk {
            header.push_str(&format!("\nrisk: {risk}"));
        }
        let mut decisions = DECISIONS.to_vec();
        decisions.sort_by_key(|decision| Some(*decision) != finding.recommendation.as_deref());
        let choices: Vec<Choice> = decisions
            .into_iter()
            .map(|decision| Choice {
                key: decision.to_string(),
                label: if Some(decision) == finding.recommendation.as_deref() {
                    format!("{decision} (recommended)")
                } else {
                    decision.to_string()
                },
            })
            .collect();
        let Some(picked) = picker.pick(&header, &choices)? else {
            return Ok(None);
        };
        said.push(format!("{}={picked}", finding.id));
    }
    let comment = console.prompt.ask("comment (enter for none): ")?;
    said.extend(comment.filter(|comment| !comment.trim().is_empty()));
    Ok(Some(said))
}

/// `#29 answered Q1, Q2 · planning resumes` / `· still blocked: <reason>`.
pub fn text(task: &TaskView, said: &[String], console: &Console) -> String {
    let ids: Vec<&str> = said
        .iter()
        .filter_map(|text| text.split_once('=').map(|(id, _)| id))
        .filter(|id| QuestionId::new(id).is_ok() || FindingId::new(id).is_ok())
        .collect();
    let answered = if ids.is_empty() {
        "answered".to_string()
    } else {
        format!("answered {}", ids.join(", "))
    };
    let outcome = match &task.blocked {
        Some(reason) => format!("still blocked: {reason}"),
        None => format!("{} resumes", task.phase),
    };
    let line = format!("{} {answered} · {outcome}", name_of(task));
    console.style.wrap(2, &line).join("\n") + "\n"
}

fn own_answer() -> Choice {
    Choice {
        key: OWN.to_string(),
        label: "own answer…".to_string(),
    }
}

impl Said {
    fn answer(&self) -> Option<QuestionAnswer> {
        match self {
            Said::Answer(answer) => Some(answer.clone()),
            _ => None,
        }
    }

    fn decision(&self) -> Option<FindingDecision> {
        match self {
            Said::Decision(decision) => Some(decision.clone()),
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
/// finding. Anything else is a comment.
fn parse(text: &str) -> Said {
    let Some((id, value)) = text.split_once('=') else {
        return Said::Comment(text.to_string());
    };
    if QuestionId::new(id).is_ok() {
        return Said::Answer(QuestionAnswer {
            question: id.to_string(),
            answer: value.to_string(),
        });
    }
    match FindingId::new(id) {
        Ok(_) => Said::Decision(FindingDecision {
            finding: id.to_string(),
            decision: value.to_string(),
        }),
        Err(_) => Said::Comment(text.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::console::Console;
    use super::*;
    use crate::cli::test_support::{
        SLUG, after, attachments_of, client, console, console_picking, finding, finding_repository,
        idle, image_file, question, question_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::finding::decision::Decision;
    use factory_core::domain::finding::finding::Finding;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::shared::error_code::ErrorCode;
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
            &client(&dir),
            SLUG.to_string(),
            vec!["the fixture was stale, try again".to_string()],
            vec![],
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
            &client(&dir),
            SLUG.to_string(),
            vec![
                "Q2=b".to_string(),
                "and keep".to_string(),
                "Q3= warn = fine, but exit 0 ".to_string(),
                "it small".to_string(),
            ],
            vec![],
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
    fn it_should_answer_with_images() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
        let bug = image_file(&dir, "bug.png", &[1, 2, 3]);
        let resumed = after(
            task_in(Phase::Planning),
            "answered",
            Phase::Planning,
            Phase::Planning,
            Some("Q1=b"),
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=b".to_string()],
            vec![bug],
        );

        assert_eq!(
            response,
            Ok(TaskView {
                attachment_names: vec!["01-bug.png".to_string()],
                ..TaskView::from(resumed.clone())
            })
        );
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
        assert_eq!(
            attachments_of(&dir),
            vec![("01-bug.png".to_string(), vec![1, 2, 3])]
        );
    }

    #[test]
    fn it_should_keep_the_task_blocked_while_questions_are_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let questions = question_repository(
            &dir,
            &[
                question("Q1", QuestionStatus::Open),
                question("Q2", QuestionStatus::Open),
            ],
        );
        let waiting = after(
            waiting_on_questions(),
            "decided",
            Phase::Planning,
            Phase::Planning,
            Some("Q1=b"),
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=b".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Ok(TaskView::from(TaskSummary {
                open_questions: 1,
                ..idle(waiting.clone())
            }))
        );
        assert_eq!(
            questions.list(&slug()).unwrap(),
            vec![
                Question {
                    answer: Some("b".to_string()),
                    ..question("Q1", QuestionStatus::Answered)
                },
                question("Q2", QuestionStatus::Open),
            ]
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting]);
    }

    #[test]
    fn it_should_resume_with_the_comment_of_an_earlier_partial_answer() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        question_repository(
            &dir,
            &[
                question("Q1", QuestionStatus::Open),
                question("Q2", QuestionStatus::Open),
            ],
        );
        let partly_answered = after(
            waiting_on_questions(),
            "decided",
            Phase::Planning,
            Phase::Planning,
            Some("Q1=b; keep it small"),
        );
        let resumed = Task {
            comment: Some("keep it small".to_string()),
            ..after(
                Task {
                    blocked: None,
                    ..partly_answered
                },
                "answered",
                Phase::Planning,
                Phase::Planning,
                Some("Q2=a"),
            )
        };
        run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=b".to_string(), "keep it small".to_string()],
            vec![],
        )
        .unwrap();

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q2=a".to_string()],
            vec![],
        );

        assert_eq!(response, Ok(TaskView::from(resumed.clone())));
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
    }

    #[test]
    fn it_should_fail_to_resume_with_a_comment_while_questions_are_open() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let asked = vec![
            question("Q1", QuestionStatus::Open),
            question("Q2", QuestionStatus::Open),
        ];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["write the plan now".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::QuestionsPending,
                "Q1, Q2 wait(s) for an answer: factory answer add-due-dates \
                 Q1=<answer> Q2=<answer>"
            ))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_questions()]);
    }

    #[test]
    fn it_should_fail_to_resume_with_a_comment_if_task_is_not_blocked() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let asked = vec![question("Q1", QuestionStatus::Open)];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["carry on".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::NotBlocked, "task is not blocked"))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_answer_a_defaulted_question() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let asked = vec![question("Q1", QuestionStatus::Defaulted)];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=a".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::QuestionNotOpen,
                "Q1 is defaulted, so it cannot be answered again"
            ))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_questions()]);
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

        let responses = [vec!["Q2=a", "Q1=b"], vec!["Q2=a", "Q9=b"], vec!["Q2= "]].map(|answers| {
            run(
                &client(&dir),
                SLUG.to_string(),
                answers.into_iter().map(String::from).collect(),
                vec![],
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    ErrorCode::QuestionNotOpen,
                    "Q1 is answered, so it cannot be answered again"
                )),
                Err(CliError::new(
                    ErrorCode::QuestionNotFound,
                    "question 'Q9' not found"
                )),
                Err(CliError::new(
                    ErrorCode::InvalidInput,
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

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=a".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::NotBlocked, "task is not blocked"))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_answer_alongside_decisions_if_task_is_not_blocked() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);
        let asked = vec![question("Q2", QuestionStatus::Open)];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=fix".to_string(), "Q2=b".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::NotBlocked, "task is not blocked"))
        );
        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![finding("F1", FindingStatus::Left)]
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Verification)]);
    }

    #[test]
    fn it_should_fail_to_answer_a_question_twice_in_one_call() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        let asked = vec![question("Q1", QuestionStatus::Open)];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=a".to_string(), "Q1=b".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "Q1 is given more than once"
            ))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_questions()]);
    }

    #[test]
    fn it_should_fail_to_decide_a_finding_twice_in_one_call() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=fix".to_string(), "F1=plan".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "F1 is given more than once"
            ))
        );
        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![finding("F1", FindingStatus::Left)]
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Verification)]);
    }

    #[test]
    fn it_should_fail_as_not_blocked_before_checking_the_answers() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let asked = vec![Question {
            answer: Some("a".to_string()),
            ..question("Q1", QuestionStatus::Answered)
        }];
        let questions = question_repository(&dir, &asked);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["Q1=b".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(ErrorCode::NotBlocked, "task is not blocked"))
        );
        assert_eq!(questions.list(&slug()).unwrap(), asked);
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_answer_while_findings_wait_for_a_decision() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
                finding("F3", FindingStatus::NeedsDecision),
            ],
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["fix both".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::DecisionsPending,
                "F2, F3 wait(s) for a decision: factory answer add-due-dates \
                 F2=<fix|leave|plan|amend> F3=<fix|leave|plan|amend>"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_fail_with_decisions_pending_if_findings_and_questions_wait() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["just a comment".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::DecisionsPending,
                "F1 wait(s) for a decision: factory answer add-due-dates F1=<fix|leave|plan|amend>"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_resume_a_task_blocked_outside_verification_despite_findings() {
        let dir = TestFactoryDir::new();
        let gap = Task {
            blocked: Some("plan gap: no spec for overdue".to_string()),
            ..task_in(Phase::Planning)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&gap));
        let pending = vec![finding("F1", FindingStatus::NeedsDecision)];
        let findings = finding_repository(&dir, &pending);
        let resumed = Task {
            blocked: None,
            comment: Some("close the gap".to_string()),
            ..after(
                gap,
                "answered",
                Phase::Planning,
                Phase::Planning,
                Some("close the gap"),
            )
        };

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["close the gap".to_string()],
            vec![],
        );

        assert_eq!(
            response,
            Ok(TaskView::from(TaskSummary {
                findings_awaiting_decision: 1,
                ..idle(resumed.clone())
            }))
        );
        assert_eq!(findings.list(&slug()).unwrap(), pending);
        assert_eq!(tasks.list().unwrap(), vec![resumed]);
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
            &client(&dir),
            SLUG.to_string(),
            vec![
                "F2=fix".to_string(),
                "keep the fix".to_string(),
                "F3=leave".to_string(),
                "small".to_string(),
            ],
            vec![],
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
    fn it_should_resume_the_task_once_its_only_finding_is_decided() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_decisions()]);
        let findings = finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
        let resumed = after(
            task_in(Phase::Verification),
            "answered",
            Phase::Verification,
            Phase::Verification,
            Some("F1=leave"),
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=leave".to_string()],
            vec![],
        );

        assert_eq!(response, Ok(TaskView::from(resumed.clone())));
        assert_eq!(
            findings.list(&slug()).unwrap(),
            vec![finding("F1", FindingStatus::Left)]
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
        let waiting = after(
            waiting_on_decisions(),
            "decided",
            Phase::Verification,
            Phase::Verification,
            Some("F1=leave"),
        );

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=leave".to_string()],
            vec![],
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

        run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=fix".to_string(), "F2=plan".to_string()],
            vec![],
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
    fn it_should_keep_what_a_human_wrote_last_with_their_decisions() {
        let dir = TestFactoryDir::new();
        let earlier = Task {
            comment: Some("keep the fix small".to_string()),
            ..task_in(Phase::Verification)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
        finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);
        let expected = Task {
            comment: Some("and add a test".to_string()),
            ..after(
                earlier,
                "decided",
                Phase::Verification,
                Phase::Verification,
                Some("F1=fix; and add a test"),
            )
        };

        run(
            &client(&dir),
            SLUG.to_string(),
            vec!["F1=fix".to_string(), "and add a test".to_string()],
            vec![],
        )
        .unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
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

        let responses = [
            vec!["F1=fix", "F2=leave"],
            vec!["F1=fix", "F9=fix"],
            vec!["F1=fix", "F3=leave"],
            vec!["F1=fix", "F1=maybe"],
        ]
        .map(|said| {
            run(
                &client(&dir),
                SLUG.to_string(),
                said.into_iter().map(String::from).collect(),
                vec![],
            )
        });

        assert_eq!(
            responses,
            [
                Err(CliError::new(
                    ErrorCode::NothingToDecide,
                    "F2 is fixed, so that decision changes nothing"
                )),
                Err(CliError::new(
                    ErrorCode::FindingNotFound,
                    "finding 'F9' not found"
                )),
                Err(CliError::new(
                    ErrorCode::NothingToDecide,
                    "F3 is left, so that decision changes nothing"
                )),
                Err(CliError::new(
                    ErrorCode::InvalidInput,
                    "unknown decision 'maybe'; expected one of: fix, leave, plan, amend"
                )),
            ]
        );
        assert_eq!(findings.list(&slug()).unwrap(), recorded);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_decisions()]);
    }

    #[test]
    fn it_should_fail_to_decide_if_the_task_is_not_in_verification() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Publishing)]);
        finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);

        assert_eq!(
            run(
                &client(&dir),
                SLUG.to_string(),
                vec!["F1=fix".to_string()],
                vec![]
            ),
            Err(CliError::new(
                ErrorCode::NotInVerification,
                "findings belong to verification or revise; the task is in publishing"
            ))
        );
    }

    #[test]
    fn it_should_answer_every_question_with_its_recommendation() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_questions()]);
        question_repository(
            &dir,
            &[question("Q1", QuestionStatus::Open), open_ended("Q2")],
        );
        let (fzf, console) = picks(&[1, 1], &[""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, Some(vec!["Q1=a".to_string(), "Q2=UTC".to_string()]));
        assert_eq!(
            std::fs::read_to_string(fzf.path().join("headers")).unwrap(),
            "Q1  What happens to a todo that is already done?\n\
             why: It decides the exit code scripts rely on.\n---\n\
             Q2  What happens to a todo that is already done?\n\
             why: It decides the exit code scripts rely on.\n---\n"
        );
        assert_eq!(
            std::fs::read_to_string(fzf.path().join("picks.in")).unwrap(),
            "-recommended\tUTC (recommended)\n-own\town answer…\n"
        );
    }

    #[test]
    fn it_should_offer_the_recommended_option_first() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_questions()]);
        question_repository(
            &dir,
            &[Question {
                recommendation: "b".to_string(),
                ..question("Q1", QuestionStatus::Open)
            }],
        );
        let (fzf, console) = picks(&[1], &[""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, Some(vec!["Q1=b".to_string()]));
        assert_eq!(
            std::fs::read_to_string(fzf.path().join("picks.in")).unwrap(),
            "b\tb) error, exit 1 (recommended)\na\ta) no-op, exit 0\n-own\town answer…\n"
        );
    }

    #[test]
    fn it_should_answer_a_question_in_own_words() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_questions()]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
        let (_fzf, console) = picks(&[3], &["only on weekdays", ""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, Some(vec!["Q1=only on weekdays".to_string()]));
    }

    #[test]
    fn it_should_send_nothing_if_the_own_answer_is_blank() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_questions()]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
        let (_fzf, console) = picks(&[3], &["  ", ""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, None);
    }

    #[test]
    fn it_should_decide_findings_interactively() {
        let dir = TestFactoryDir::new();
        task_repository(
            &dir,
            &[Task {
                blocked: Some("a finding waits".to_string()),
                ..task_in(Phase::Verification)
            }],
        );
        finding_repository(
            &dir,
            &[
                finding("F1", FindingStatus::Fixed),
                finding("F2", FindingStatus::NeedsDecision),
            ],
        );
        let (fzf, console) = picks(&[1], &[""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, Some(vec!["F2=fix".to_string()]));
        assert_eq!(
            std::fs::read_to_string(fzf.path().join("picks.in")).unwrap(),
            "fix\tfix (recommended)\nleave\tleave\nplan\tplan\namend\tamend\n"
        );
    }

    #[test]
    fn it_should_offer_amend_first_if_recommended() {
        let dir = TestFactoryDir::new();
        task_repository(
            &dir,
            &[Task {
                blocked: Some("a finding waits".to_string()),
                ..task_in(Phase::Verification)
            }],
        );
        finding_repository(
            &dir,
            &[Finding {
                recommendation: Some(Decision::Amend),
                ..finding("F2", FindingStatus::NeedsDecision)
            }],
        );
        let (fzf, console) = picks(&[1], &[""]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, Some(vec!["F2=amend".to_string()]));
        assert_eq!(
            std::fs::read_to_string(fzf.path().join("picks.in")).unwrap(),
            "amend\tamend (recommended)\nfix\tfix\nleave\tleave\nplan\tplan\n"
        );
    }

    #[test]
    fn it_should_send_the_comment_typed_last() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_questions()]);
        question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
        let (_fzf, console) = picks(&[1], &["store in UTC"]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(
            said,
            Some(vec!["Q1=a".to_string(), "store in UTC".to_string()])
        );
    }

    #[test]
    fn it_should_send_nothing_if_cancelled() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[waiting_on_questions()]);
        question_repository(
            &dir,
            &[
                question("Q1", QuestionStatus::Open),
                question("Q2", QuestionStatus::Open),
            ],
        );
        let (_fzf, console) = picks(&[1, 0], &[]);

        let said = ask(&client(&dir), &console, SLUG).unwrap();

        assert_eq!(said, None);
        assert_eq!(tasks.list().unwrap(), vec![waiting_on_questions()]);
    }

    #[test]
    fn it_should_say_the_task_resumes_after_an_answer() {
        let said = ["Q1=a".to_string(), "Q2=b".to_string(), "thanks".to_string()];

        assert_eq!(
            text(&numbered_view(None), &said, &console()),
            "#29 answered Q1, Q2 · planning resumes\n"
        );
        assert_eq!(
            text(&numbered_view(None), &["try again".to_string()], &console()),
            "#29 answered · planning resumes\n"
        );
    }

    #[test]
    fn it_should_say_the_task_is_still_blocked_after_a_partial_answer() {
        assert_eq!(
            text(
                &numbered_view(Some("1 question(s)")),
                &["Q1=a".to_string()],
                &console()
            ),
            "#29 answered Q1 · still blocked: 1 question(s)\n"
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

    fn open_ended(id: &str) -> Question {
        Question {
            options: vec![],
            recommendation: "UTC".to_string(),
            ..question(id, QuestionStatus::Open)
        }
    }

    fn picks(picks: &[usize], typed: &[&str]) -> (tempfile::TempDir, Console) {
        let fzf = tempfile::tempdir().unwrap();
        let console = console_picking(fzf.path(), picks, typed);
        (fzf, console)
    }

    fn numbered_view(blocked: Option<&str>) -> TaskView {
        TaskView {
            number: Some(29),
            blocked: blocked.map(String::from),
            ..TaskView::from(task_in(Phase::Planning))
        }
    }
}
