use super::error::CliError;
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::views::task_view::TaskListView;

pub fn run(finder: &TaskFinder, waiting: bool) -> Result<TaskListView, CliError> {
    Ok(if waiting {
        TaskListView::waiting(finder.list_waiting_on_human()?)
    } else {
        TaskListView::all(finder.list()?)
    })
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::cli::test_support::{now, some_task, task_in, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_slug::TaskSlug;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_list_all_tasks() {
        let dir = TestFactoryDir::new();
        let older = some_task();
        let newer = Task {
            slug: TaskSlug::new("json-output").unwrap(),
            created_at: now() + Duration::seconds(1),
            needs_human: Some("which format?".to_string()),
            ..task_in(Phase::Building)
        };
        let finder = TaskFinder::new(task_repository(&dir, &[newer.clone(), older.clone()]));

        let response = run(&finder, false);

        assert_eq!(response, Ok(TaskListView::all(vec![older, newer])));
    }

    #[test]
    fn it_should_list_only_the_tasks_waiting_on_a_human() {
        let dir = TestFactoryDir::new();
        let named = |slug: &str, task: Task| Task {
            slug: TaskSlug::new(slug).unwrap(),
            ..task
        };
        let backlog = named("a-backlog", some_task());
        let planning = named("b-planning", task_in(Phase::Planning));
        let ready = named("c-ready", task_in(Phase::ReadyForDevelopment));
        let stuck = named(
            "d-stuck",
            Task {
                needs_human: Some("which format?".to_string()),
                ..task_in(Phase::Building)
            },
        );
        let published = named("e-published", task_in(Phase::Published));
        let done = named("f-done", task_in(Phase::Closed));
        let finder = TaskFinder::new(task_repository(
            &dir,
            &[
                backlog.clone(),
                planning,
                ready.clone(),
                stuck.clone(),
                published,
                done,
            ],
        ));

        let response = run(&finder, true);

        assert_eq!(
            response,
            Ok(TaskListView::waiting(vec![backlog, ready, stuck]))
        );
    }

    #[test]
    fn it_should_list_nothing_if_there_are_no_tasks() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(run(&finder, false), Ok(TaskListView::all(vec![])));
    }

    #[test]
    fn it_should_say_nothing_is_waiting_if_no_task_waits_on_a_human() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[task_in(Phase::Closed)]));

        let response = run(&finder, true);

        assert_eq!(response, Ok(TaskListView::waiting(vec![])));
        assert_eq!(response.unwrap().to_string(), "no task is waiting on you\n");
    }
}
