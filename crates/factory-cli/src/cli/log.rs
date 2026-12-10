use super::client::Client;
use super::console::Console;
use super::error::CliError;
use super::relative_time::{ago, parse};
use factory_core::api::query::Query;
use factory_core::views::timeline_view::{TimelineEntryView, TimelineView};

pub fn run(client: &Client, task: String) -> Result<TimelineView, CliError> {
    client.query(Query::Timeline { task })
}

/// The timeline as `history` prints it, with relative times and the checks
/// of a gate under it.
pub fn text(view: &TimelineView, console: &Console) -> String {
    if view.entries.is_empty() {
        return view.to_string();
    }
    let entries: Vec<(String, String)> = view
        .entries
        .iter()
        .map(|entry| {
            let at = match entry {
                TimelineEntryView::History { at, .. }
                | TimelineEntryView::Session { at, .. }
                | TimelineEntryView::Gate { at, .. }
                | TimelineEntryView::RunFailed { at, .. } => at,
            };
            let when = parse(at).map_or_else(|| at.clone(), |at| ago(at, console.clock.as_ref()));
            // An entry's text starts with its absolute time, 19 characters.
            let text = entry.to_string();
            (when, text.get(19..).unwrap_or_default().to_string())
        })
        .collect();
    let width = entries
        .iter()
        .map(|(when, _)| when.chars().count())
        .max()
        .unwrap_or(0);
    entries
        .into_iter()
        .map(|(when, rest)| format!("{when:<width$}{rest}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, console, some_task, task_repository};
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::timeline_view::TimelineEntryView;

    #[test]
    fn it_should_show_the_timeline_of_a_task() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[some_task()]);

        let response = run(&client(&dir), SLUG.to_string());

        assert_eq!(
            response,
            Ok(TimelineView {
                slug: SLUG.to_string(),
                entries: vec![TimelineEntryView::History {
                    at: "2026-01-01T00:00:00+00:00".to_string(),
                    phase: "backlog".to_string(),
                    event: "created".to_string(),
                    from: "backlog".to_string(),
                    to: "backlog".to_string(),
                    note: None,
                    details: None,
                }],
            })
        );
    }

    #[test]
    fn it_should_show_the_log_with_relative_times() {
        let view = TimelineView {
            slug: SLUG.to_string(),
            entries: vec![TimelineEntryView::Gate {
                at: "2025-12-31T23:45:00+00:00".to_string(),
                phase: "building".to_string(),
                passed: false,
                checks: vec![],
            }],
        };

        assert_eq!(
            text(&view, &console()),
            "15m ago  [building]  gate failed\n"
        );
    }
}
