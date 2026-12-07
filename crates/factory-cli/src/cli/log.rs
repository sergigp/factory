use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::timeline_view::TimelineView;

pub fn run(client: &Client, task: String) -> Result<TimelineView, CliError> {
    client.query(Query::Timeline { task })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, some_task, task_repository};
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
}
