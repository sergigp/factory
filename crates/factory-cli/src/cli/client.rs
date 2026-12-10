use std::path::PathBuf;

use super::error::CliError;
use super::transport::{LogLines, SchedulerRequest, TaskEvents, Transport};
use factory_core::api::command::Command;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;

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
        T: TryFrom<Reply, Error = ApiError>,
    {
        self.transport
            .execute(&self.project, command)?
            .try_into()
            .map_err(CliError::from)
    }

    /// Sends a query and takes the view its verb answers with.
    pub fn query<T>(&self, query: Query) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = ApiError>,
    {
        self.transport
            .query(&self.project, query)?
            .try_into()
            .map_err(CliError::from)
    }

    /// Asks the server to start the task's agent now.
    pub fn run(&self, task: &str) -> Result<TaskView, CliError> {
        self.transport.run(&self.project, task)
    }

    /// The events of a task, from the moment this returns.
    pub fn events(&self, task: &str) -> Result<TaskEvents, CliError> {
        self.transport.events(&self.project, task)
    }

    /// The lines of the task's followed log: the last `tail`, then live.
    pub fn log_lines(&self, task: &str, tail: usize) -> Result<LogLines, CliError> {
        self.transport.log_lines(&self.project, task, tail)
    }

    pub fn scheduler(&self, request: SchedulerRequest) -> Result<SchedulerView, CliError> {
        self.transport.scheduler(request)
    }

    /// The project the command line was told to act on with `--project`.
    pub fn named_project(&self) -> Option<String> {
        self.project.project.clone()
    }

    /// Sends a command as if the command line worked in `directory`, a
    /// path on the factory's machine.
    pub fn execute_from<T>(&self, directory: PathBuf, command: Command) -> Result<T, CliError>
    where
        T: TryFrom<Reply, Error = ApiError>,
    {
        let project = ProjectSelector {
            directory,
            ..self.project.clone()
        };
        self.transport
            .execute(&project, command)?
            .try_into()
            .map_err(CliError::from)
    }
}
