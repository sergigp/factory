use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::relative_time::{ago, parse};
use factory_core::api::query::Query;
use factory_core::views::history_view::HistoryView;

pub fn run(client: &Client, task: String) -> Result<HistoryView, CliError> {
    client.query(Query::History { task })
}

/// One line per entry, oldest first, as `5m ago  [backlog]  created`.
pub fn text(view: &HistoryView, console: &Console) -> String {
    let times: Vec<String> = view
        .0
        .iter()
        .map(|entry| {
            parse(&entry.at).map_or_else(|| entry.at.clone(), |at| ago(at, console.clock.as_ref()))
        })
        .collect();
    let width = times
        .iter()
        .map(|time| time.chars().count())
        .max()
        .unwrap_or(0);
    view.0
        .iter()
        .zip(times)
        .map(|(entry, time)| {
            let phases = if entry.from == entry.to {
                format!("[{}]", entry.from)
            } else {
                format!("[{}] -> [{}]", entry.from, entry.to)
            };
            let note = entry.note.as_ref().map(|note| format!(": {note}"));
            format!(
                "{time:<width$}  {phases}  {}{}\n",
                entry.event,
                note.unwrap_or_default()
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, after, client, console, some_task, task_repository};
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

    #[test]
    fn it_should_show_history_with_relative_times() {
        let view = HistoryView(vec![
            entry("created", "backlog", "backlog", None),
            entry("started", "backlog", "planning", Some("go")),
        ]);

        assert_eq!(
            text(&view, &console()),
            "just now  [backlog]  created\n\
             just now  [backlog] -> [planning]  started: go\n"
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
