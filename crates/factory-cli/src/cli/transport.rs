use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

/// How a command or a query reaches the factory: over HTTP to the factory
/// server, or in this process.
pub trait Transport {
    fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, CliError>;

    fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, CliError>;
}
