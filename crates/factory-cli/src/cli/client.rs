use std::path::PathBuf;

use super::error::CliError;
use super::transport::Transport;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;

/// How every verb reaches the factory: through a transport, with the
/// project the command line was asked to act on.
pub struct Client {
    transport: Box<dyn Transport>,
    project: ProjectSelector,
}

impl Client {
    pub fn new(transport: Box<dyn Transport>, project: ProjectSelector) -> Self {
        Self { transport, project }
    }

    /// Sends a command and takes the view its verb answers with.
    pub fn execute<T>(&self, command: Command) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = CliError>,
    {
        self.transport.execute(&self.project, command)?.try_into()
    }

    /// Sends a query and takes the view its verb answers with.
    pub fn query<T>(&self, query: Query) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = CliError>,
    {
        self.transport.query(&self.project, query)?.try_into()
    }

    /// Sends a command as if the command line worked in `directory`, a
    /// path on the factory's machine.
    pub fn execute_from<T>(&self, directory: PathBuf, command: Command) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = CliError>,
    {
        let project = ProjectSelector {
            directory,
            ..self.project.clone()
        };
        self.transport.execute(&project, command)?.try_into()
    }
}
