use super::error::CliError;
use factory_core::domain::services::plan_reviewer::{PlanReviewer, PlanReviewerApi};
use factory_core::domain::services::task_lister::{TaskLister, TaskListerApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::task_view::TaskView;

pub fn run(
    reviewer: &PlanReviewer,
    lister: &TaskLister,
    task: String,
) -> Result<TaskView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(lister.summarise(reviewer.build(&slug)?)?.into())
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
    fn it_should_start_the_build_of_an_approved_plan() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
        let reviewer = PlanReviewer::new(tasks.clone(), clock());
        let expected = Task {
            phase: Phase::Building,
            ..after(
                task_in(Phase::ReadyToBuild),
                "approved",
                Phase::ReadyToBuild,
                Phase::Building,
                None,
            )
        };

        let response = run(&reviewer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_tell_building_that_the_plan_was_revised() {
        let dir = TestFactoryDir::new();
        let revised = Task {
            note: Some("plan revised after: plan gap: the design has no test plan".to_string()),
            ..after(
                task_in(Phase::ReadyToBuild),
                "approved",
                Phase::ReadyToBuild,
                Phase::Building,
                None,
            )
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&revised));
        let reviewer = PlanReviewer::new(tasks.clone(), clock());
        let expected = Task {
            phase: Phase::Building,
            ..after(
                revised,
                "approved",
                Phase::ReadyToBuild,
                Phase::Building,
                Some("plan revised after: plan gap: the design has no test plan"),
            )
        };

        let response = run(&reviewer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(response, Ok(TaskView::from(expected.clone())));
        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_not_tell_building_about_a_revision_made_before_anything_was_built() {
        let dir = TestFactoryDir::new();
        let revised = Task {
            note: Some("plan revised after: name the error".to_string()),
            ..task_in(Phase::ReadyToBuild)
        };
        let tasks = task_repository(&dir, std::slice::from_ref(&revised));
        let reviewer = PlanReviewer::new(tasks.clone(), clock());
        let expected = Task {
            phase: Phase::Building,
            ..after(
                revised,
                "approved",
                Phase::ReadyToBuild,
                Phase::Building,
                None,
            )
        };

        run(&reviewer, &task_lister(&dir, &[]), SLUG.to_string()).unwrap();

        assert_eq!(tasks.list().unwrap(), vec![expected]);
    }

    #[test]
    fn it_should_fail_to_build_if_plan_is_not_ready() {
        let dir = TestFactoryDir::new();
        let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
        let reviewer = PlanReviewer::new(tasks.clone(), clock());

        let response = run(&reviewer, &task_lister(&dir, &[]), SLUG.to_string());

        assert_eq!(
            response,
            Err(CliError::new(
                "illegal-move",
                "cannot build a task in planning"
            ))
        );
        assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
    }
}
