use super::error::CliError;
use factory_core::domain::services::question_answerer::{QuestionAnswerer, QuestionAnswererApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(
    answerer: &QuestionAnswerer,
    task: String,
    text: Option<String>,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(answerer.answer(&slug, text)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, clock, task_in, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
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
        let answerer = QuestionAnswerer::new(tasks.clone(), clock());
        let expected = after(
            task_in(Phase::Building),
            "answered",
            Phase::Building,
            Phase::Building,
            Some("the fixture was stale, try again"),
        );

        let response = run(
            &answerer,
            SLUG.to_string(),
            Some("the fixture was stale, try again".to_string()),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_answer_if_task_is_not_waiting() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let answerer = QuestionAnswerer::new(tasks.clone(), clock());

        let response = run(&answerer, SLUG.to_string(), None);

        assert_eq!(
            response,
            Err(CliError::new("task is not waiting on a human"))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }
}
