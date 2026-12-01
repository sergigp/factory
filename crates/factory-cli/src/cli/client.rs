use super::error::CliError;
use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::wiring::Services;

/// How every verb reaches the factory: the API, with the project the
/// command line was asked to act on.
pub struct Client {
    api: Api,
    project: ProjectSelector,
}

impl Client {
    pub fn new(api: Api, project: ProjectSelector) -> Self {
        Self { api, project }
    }

    /// Sends a command and takes the view its verb answers with.
    pub fn execute<T>(&self, command: Command) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = CliError>,
    {
        self.api.execute(&self.project, command)?.try_into()
    }

    /// Sends a query and takes the view its verb answers with.
    pub fn query<T>(&self, query: Query) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = CliError>,
    {
        self.api.query(&self.project, query)?.try_into()
    }

    /// The services of the project, for `run`, which is not in the API yet.
    pub fn services(&self) -> Result<Services, CliError> {
        self.api.open(&self.project)
    }
}
