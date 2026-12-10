use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;
use factory_server::events::Event;

/// What happens to a task from now on, as the server says it. It ends
/// with an error if the server stops saying.
pub type TaskEvents = Box<dyn Iterator<Item = Result<Event, CliError>> + Send>;

/// The lines of a followed log, as the server says them, then `End`. It
/// ends with an error if the server stops saying.
pub type LogLines = Box<dyn Iterator<Item = Result<LogLine, CliError>> + Send>;

/// What a followed log says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogLine {
    Line(String),
    /// The session that wrote the log is over.
    End,
}

/// What the command line asks of the server's scheduler. A project is
/// named as `--project` names it; none means every project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulerRequest {
    Status,
    Pause { project: Option<String> },
    Resume { project: Option<String> },
}

/// How a command or a query reaches the factory: over HTTP to the factory
/// server, or in this process. Only the server runs agents: what is asked
/// of its scheduler has no meaning in this process.
pub trait Transport {
    fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, CliError>;

    fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, CliError>;

    /// Starts the task's agent now, ahead of the queue. Answers with the
    /// task once its run holds it.
    fn run(&self, project: &ProjectSelector, task: &str) -> Result<TaskView, CliError>;

    fn scheduler(&self, request: SchedulerRequest) -> Result<SchedulerView, CliError>;

    /// The events of a task, from the moment this returns.
    fn events(&self, project: &ProjectSelector, task: &str) -> Result<TaskEvents, CliError>;

    /// `GET …/logs?follow=true&tail=<tail>`: the followed log's lines, then
    /// `End`.
    fn log_lines(
        &self,
        project: &ProjectSelector,
        task: &str,
        tail: usize,
    ) -> Result<LogLines, CliError>;
}
