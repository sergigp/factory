use super::error::CliError;
use factory_core::domain::services::question_finder::{QuestionFinder, QuestionFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::question_view::QuestionListView;

pub fn run(
    finder: &QuestionFinder,
    task: String,
    open: bool,
) -> Result<QuestionListView, CliError> {
    let slug = TaskSlug::new(task)?;
    let view = QuestionListView::new(&slug, finder.list(&slug)?);
    Ok(if open { view.only_open() } else { view })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, question, question_repository, task_in, task_repository};
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::question_view::QuestionView;

    #[test]
    fn it_should_list_every_question_in_the_order_asked() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let finder = QuestionFinder::new(tasks, question_repository(&dir, &some_questions()));

        let response = run(&finder, SLUG.to_string(), false);

        assert_eq!(
            response,
            Ok(QuestionListView {
                slug: "add-due-dates".to_string(),
                open: 1,
                questions: some_questions().map(QuestionView::from).to_vec(),
            })
        );
    }

    #[test]
    fn it_should_list_only_the_questions_that_wait_for_a_human() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let finder = QuestionFinder::new(tasks, question_repository(&dir, &some_questions()));
        let [_, _, _, open] = some_questions();

        let response = run(&finder, SLUG.to_string(), true);

        assert_eq!(
            response,
            Ok(QuestionListView {
                slug: "add-due-dates".to_string(),
                open: 1,
                questions: vec![QuestionView::from(open)],
            })
        );
    }

    #[test]
    fn it_should_print_the_questions_and_how_to_answer_them() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let finder = QuestionFinder::new(tasks, question_repository(&dir, &some_questions()));

        let printed = run(&finder, SLUG.to_string(), false).unwrap().to_string();

        assert_eq!(
            printed,
            "add-due-dates  4 questions, 1 open\n  \
             Q1   [planning, answered]\n       \
             What happens to a todo that is already done?\n       \
             why: It decides the exit code scripts rely on.\n         \
             a) no-op, exit 0  <- recommended\n         \
             b) error, exit 1\n       \
             answer: b) error, exit 1\n  \
             Q2   [planning, answered]\n       \
             What happens to a todo that is already done?\n       \
             why: It decides the exit code scripts rely on.\n         \
             a) no-op, exit 0  <- recommended\n         \
             b) error, exit 1\n       \
             answer: warn, but exit 0\n  \
             Q3   [planning, defaulted]\n       \
             What happens to a todo that is already done?\n       \
             why: It decides the exit code scripts rely on.\n         \
             a) no-op, exit 0  <- recommended\n         \
             b) error, exit 1\n       \
             left to the recommendation: a) no-op, exit 0\n  \
             Q4   [planning, open]\n       \
             What happens to a todo that is already done?\n       \
             why: It decides the exit code scripts rely on.\n         \
             a) no-op, exit 0  <- recommended\n         \
             b) error, exit 1\n  \
             answer:  factory answer add-due-dates Q4=<answer>\n"
        );
    }

    #[test]
    fn it_should_say_so_if_there_are_no_questions() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let finder = QuestionFinder::new(tasks, question_repository(&dir, &[]));

        let printed = run(&finder, SLUG.to_string(), false).unwrap().to_string();

        assert_eq!(printed, "add-due-dates  no questions\n");
    }

    #[test]
    fn it_should_fail_to_list_for_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder =
            QuestionFinder::new(task_repository(&dir, &[]), question_repository(&dir, &[]));

        assert_eq!(
            run(&finder, SLUG.to_string(), false),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }

    fn some_questions() -> [Question; 4] {
        [
            Question {
                answer: Some("b".to_string()),
                ..question("Q1", QuestionStatus::Answered)
            },
            Question {
                answer: Some("warn, but exit 0".to_string()),
                ..question("Q2", QuestionStatus::Answered)
            },
            question("Q3", QuestionStatus::Defaulted),
            question("Q4", QuestionStatus::Open),
        ]
    }
}
