use super::error::CliError;
use super::transport::Transport;
use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

/// Calls the core's API in this process, with no server. The command
/// tests use it: they stay fast and need no port.
pub struct InProcessTransport {
    api: Api,
}

impl InProcessTransport {
    pub fn new(api: Api) -> Self {
        Self { api }
    }
}

impl Transport for InProcessTransport {
    fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, CliError> {
        self.api.execute(project, command)
    }

    fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, CliError> {
        self.api.query(project, query)
    }
}
