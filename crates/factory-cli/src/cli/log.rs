use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::timeline_view::TimelineView;

pub fn run(client: &Client, task: String) -> Result<TimelineView, CliError> {
    client.query(Query::Timeline { task })
}
