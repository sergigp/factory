use super::error::CliError;
use factory_core::domain::services::task_finder::{TaskFinder, TaskFinderApi};
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::views::history_view::HistoryView;

pub fn run(finder: &TaskFinder, task: String) -> Result<HistoryView, CliError> {
    let slug = TaskSlug::new(task)?;
    Ok(finder.find(&slug)?.history.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, some_task, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::history_view::HistoryEntryView;

    #[test]
    fn it_should_show_everything_that_happened_to_a_task() {
        let dir = TestFactoryDir::new();
        let task = after(
            after(
                some_task(),
                "started",
                Phase::Backlog,
                Phase::Planning,
                None,
            ),
            "gate failed",
            Phase::Planning,
            Phase::Planning,
            Some("change validates"),
        );
        let finder = TaskFinder::new(task_repository(&dir, &[task]));

        let response = run(&finder, SLUG.to_string());

        assert_eq!(
            response,
            Ok(HistoryView(vec![
                entry("created", "backlog", "backlog", None),
                entry("started", "backlog", "planning", None),
                entry(
                    "gate failed",
                    "planning",
                    "planning",
                    Some("change validates")
                ),
            ]))
        );
    }

    #[test]
    fn it_should_fail_to_show_the_history_of_a_missing_task() {
        let dir = TestFactoryDir::new();
        let finder = TaskFinder::new(task_repository(&dir, &[]));

        assert_eq!(
            run(&finder, SLUG.to_string()),
            Err(CliError::new("not-found", "task 'add-due-dates' not found"))
        );
    }

    fn entry(event: &str, from: &str, to: &str, note: Option<&str>) -> HistoryEntryView {
        HistoryEntryView {
            at: "2026-01-01T00:00:00+00:00".to_string(),
            event: event.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            note: note.map(String::from),
        }
    }
}
