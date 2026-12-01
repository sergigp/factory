use super::error::CliError;
use factory_core::domain::services::plan_reviewer::{PlanReviewer, PlanReviewerApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::shared::errors::ValidationError;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

const MISSING_FEEDBACK: &str = "feedback must not be empty";

pub fn run(
    reviewer: &PlanReviewer,
    lister: &TaskLister,
    task: String,
    text: String,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    let feedback = text.trim().to_string();
    if feedback.is_empty() {
        return Err(ValidationError(MISSING_FEEDBACK.to_string()).into());
    }
    Ok(lister
        .summarise(reviewer.give_feedback(&slug, feedback)?)?
        .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, clock, task_in, task_lister, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_task_repository::TaskRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_send_a_plan_back_to_planning() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let reviewer = PlanReviewer::new(tasks.clone(), clock());
        let expected = Task {
            phase: Phase::Planning,
            ..after(
                task_in(Phase::ReadyToBuild),
                "feedback",
                Phase::ReadyToBuild,
                Phase::Planning,
                Some("split the migration out"),
            )
        };

        let response = run(
            &reviewer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            " split the migration out ".to_string(),
        );

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_give_feedback_if_plan_is_not_ready() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
        let reviewer = PlanReviewer::new(tasks.clone(), clock());

        let response = run(
            &reviewer,
            &task_lister(&dir, &[]),
            SLUG.to_string(),
            "too late".to_string(),
        );

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot give feedback on a task in building"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
    }

    #[test]
    fn it_should_fail_to_give_feedback_if_text_is_empty() {
        let dir = TestFactoryDir::new();
        let reviewer = PlanReviewer::new(task_repository(&dir, &[]), clock());

        assert_eq!(
            run(
                &reviewer,
                &task_lister(&dir, &[]),
                SLUG.to_string(),
                "  ".to_string()
            ),
            Err(CliError::new("invalid-input", "feedback must not be empty"))
        );
    }
}
