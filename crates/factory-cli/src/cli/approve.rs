use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String) -> Result<TaskView, CliError> {
    client.execute(Command::Approve { task })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cli::test_support::{
        SLUG, client_over, ports, slug, some_activity, task_in, task_repository,
    };
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::wiring::Ports;

    #[test]
    fn it_should_approve_a_task_in_review() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Review)]);
        let pull_requests = Arc::new(FakePullRequestRepository::with_activity(
            &slug(),
            some_activity(),
        ));
        let client = client_over(
            &dir,
            Ports {
                pull_requests: pull_requests.clone(),
                ..ports(&dir)
            },
        );

        let response = run(&client, SLUG.to_string()).map(|task| task.phase);

        assert_eq!(
            (response, pull_requests.comments()),
            (Ok("review".to_string()), vec!["/approve".to_string()])
        );
    }
}
