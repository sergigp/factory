use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::history_view::HistoryView;

pub fn run(client: &Client, task: String) -> Result<HistoryView, CliError> {
    client.query(Query::History { task })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, client, some_task, task_repository};
    use factory_core::domain::shared::error_code::ErrorCode;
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
        task_repository(&dir, &[task]);

        let response = run(&client(&dir), SLUG.to_string());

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

        assert_eq!(
            run(&client(&dir), SLUG.to_string()),
            Err(CliError::new(
                ErrorCode::NotFound,
                "task 'add-due-dates' not found"
            ))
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
