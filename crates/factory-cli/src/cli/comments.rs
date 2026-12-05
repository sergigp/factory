use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::comment_view::CommentListView;

pub fn run(client: &Client, task: String) -> Result<CommentListView, CliError> {
    client.query(Query::Comments { task })
}
