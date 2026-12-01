use super::QuestionArgs;
use super::error::CliError;
use factory_core::domain::question::question_draft::QuestionDraft;
use factory_core::domain::services::question_recorder::{QuestionRecorder, QuestionRecorderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::question_view::QuestionView;

pub fn run(
    recorder: &QuestionRecorder,
    task: String,
    args: QuestionArgs,
) -> Result<QuestionView, CliError> {
    let slug = TaskSlug::new(task)?;
    let draft = QuestionDraft {
        question: args.question,
        context: args.context,
        options: args.option,
        recommendation: args.recommendation,
    };
    Ok(recorder.ask(&slug, draft)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, question, question_repository, slug, task_in, task_repository,
    };
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::file_question_repository::QuestionRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_ask_a_question_with_the_next_id_in_the_tasks_phase() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let earlier = Question {
            answer: Some("a".to_string()),
            ..question("Q1", QuestionStatus::Answered)
        };
        let questions = question_repository(&dir, std::slice::from_ref(&earlier));
        let recorder = QuestionRecorder::new(tasks, questions.clone());
        let expected = Question {
            phase: Phase::Building,
            ..question("Q2", QuestionStatus::Open)
        };

        let response = run(&recorder, SLUG.to_string(), with_options());

        assert_eq!(response, Ok(QuestionView::from(expected.clone())));
        assert_eq!(questions.list(&slug()).unwrap(), vec![earlier, expected]);
    }

    #[test]
    fn it_should_ask_an_open_ended_question() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let questions = question_repository(&dir, &[]);
        let recorder = QuestionRecorder::new(tasks, questions.clone());
        let args = QuestionArgs {
            context: None,
            option: vec![],
            recommendation: "keep the current exit codes".to_string(),
            ..with_options()
        };
        let expected = Question {
            context: None,
            options: vec![],
            recommendation: "keep the current exit codes".to_string(),
            ..question("Q1", QuestionStatus::Open)
        };

        let response = run(&recorder, SLUG.to_string(), args);

        assert_eq!(response, Ok(QuestionView::from(expected.clone())));
        assert_eq!(questions.list(&slug()).unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_ask_a_question_the_factory_cannot_accept() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let questions = question_repository(&dir, &[]);
        let recorder = QuestionRecorder::new(tasks, questions.clone());
        let rejected = [
            QuestionArgs {
                question: " ".to_string(),
                ..with_options()
            },
            QuestionArgs {
                recommendation: String::new(),
                ..with_options()
            },
            QuestionArgs {
                recommendation: "c".to_string(),
                ..with_options()
            },
            QuestionArgs {
                option: vec!["no-op, exit 0".to_string()],
                ..with_options()
            },
            QuestionArgs {
                option: vec!["no-op, exit 0".to_string(), "".to_string()],
                ..with_options()
            },
            QuestionArgs {
                option: vec!["x".to_string(); 27],
                ..with_options()
            },
        ];

        let responses: Vec<Result<QuestionView, CliError>> = rejected
            .into_iter()
            .map(|args| run(&recorder, SLUG.to_string(), args))
            .collect();

        assert_eq!(
            responses,
            vec![
                Err(CliError::new(
                    "invalid-input",
                    "a question's text cannot be empty"
                )),
                Err(CliError::new(
                    "invalid-input",
                    "a question's recommendation cannot be empty"
                )),
                Err(CliError::new(
                    "unknown-recommendation",
                    "the recommendation must be one of the options' letters (a, b): 'c'"
                )),
                Err(CliError::new(
                    "single-option",
                    "a question with options needs at least two; with one there is nothing to \
                     choose"
                )),
                Err(CliError::new(
                    "invalid-input",
                    "a question's option cannot be empty"
                )),
                Err(CliError::new(
                    "too-many-options",
                    "a question can offer at most 26 options"
                )),
            ]
        );
        assert_eq!(questions.list(&slug()).unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_ask_in_a_phase_where_no_agent_works() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Published)]);
        let questions = question_repository(&dir, &[]);
        let recorder = QuestionRecorder::new(tasks, questions.clone());

        let response = run(&recorder, SLUG.to_string(), with_options());

        assert_eq!(
            response,
            Err(CliError::new(
                "not-askable",
                "a task in published cannot ask a human: no agent works in that phase"
            ))
        );
        assert_eq!(questions.list(&slug()).unwrap(), vec![]);
    }

    #[test]
    fn it_should_fail_to_ask_for_a_missing_task() {
        let dir = TestFactoryDir::new();
        let recorder =
            QuestionRecorder::new(task_repository(&dir, &[]), question_repository(&dir, &[]));

        assert_eq!(
            run(&recorder, SLUG.to_string(), with_options()),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }

    /// The arguments that ask `question(_, QuestionStatus::Open)`.
    fn with_options() -> QuestionArgs {
        QuestionArgs {
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            option: vec!["no-op, exit 0".to_string(), "error, exit 1".to_string()],
            recommendation: "a".to_string(),
        }
    }
}
