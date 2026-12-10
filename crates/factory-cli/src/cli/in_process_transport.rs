use super::error::CliError;
use super::transport::{LogLines, SchedulerRequest, TaskEvents, Transport};
use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::scheduler_view::SchedulerView;
use factory_core::views::task_view::TaskView;

const NO_SERVER: &str = "only a factory server runs agents: there is none in this process";

/// Calls the core's API in this process, with no server. The command
/// tests use it: they stay fast and need no port. The commands that ask
/// the server to run agents are tested against a server.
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
        Ok(self.api.execute(project, command)?)
    }

    fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, CliError> {
        Ok(self.api.query(project, query)?)
    }

    fn run(&self, _project: &ProjectSelector, _task: &str) -> Result<TaskView, CliError> {
        Err(CliError::new(ErrorCode::Internal, NO_SERVER))
    }

    fn scheduler(&self, _request: SchedulerRequest) -> Result<SchedulerView, CliError> {
        Err(CliError::new(ErrorCode::Internal, NO_SERVER))
    }

    fn events(&self, _project: &ProjectSelector, _task: &str) -> Result<TaskEvents, CliError> {
        Err(CliError::new(ErrorCode::Internal, NO_SERVER))
    }

    fn log_lines(
        &self,
        _project: &ProjectSelector,
        _task: &str,
        _tail: usize,
    ) -> Result<LogLines, CliError> {
        Err(CliError::new(ErrorCode::Internal, NO_SERVER))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, task_repository, waiting_on_an_agent};
    use crate::cli::transport::SchedulerRequest;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_fail_to_ask_for_agents_with_no_server() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[waiting_on_an_agent()]);
        let client = client(&dir);

        let asked = (
            client.run(SLUG),
            client.scheduler(SchedulerRequest::Status),
            client.events(SLUG).map(|_| ()),
            client.log_lines(SLUG, 20).map(|_| ()),
        );

        assert_eq!(
            asked,
            (
                Err(CliError::new(ErrorCode::Internal, NO_SERVER)),
                Err(CliError::new(ErrorCode::Internal, NO_SERVER)),
                Err(CliError::new(ErrorCode::Internal, NO_SERVER)),
                Err(CliError::new(ErrorCode::Internal, NO_SERVER)),
            )
        );
    }
}
