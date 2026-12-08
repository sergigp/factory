use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(
    client: &Client,
    task: String,
    route: String,
    reason: Option<String>,
) -> Result<TaskView, CliError> {
    client.execute(Command::Route {
        task,
        route,
        reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, task_in, task_repository};
    use factory_core::domain::shared::error_code::ErrorCode;
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_print_the_task_with_its_route() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Review)]);

        let response = run(&client(&dir), SLUG.to_string(), "human".to_string(), None);

        let route_line = response.map(|task| {
            (task.to_string().lines())
                .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
                .find(|line| line.starts_with("route:"))
        });
        assert_eq!(
            route_line,
            Ok(Some("route: human (forced by a person)".to_string()))
        );
    }

    #[test]
    fn it_should_fail_if_the_route_is_unknown() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Review)]);

        let response = run(&client(&dir), SLUG.to_string(), "later".to_string(), None);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "unknown route 'later'; expected one of: auto, human"
            ))
        );
    }
}
