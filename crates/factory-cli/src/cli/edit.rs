use super::client::Client;
use super::error::CliError;
use factory_core::api::command::Command;
use factory_core::views::task_view::TaskView;

pub fn run(client: &Client, task: String, description: String) -> Result<TaskView, CliError> {
    client.execute(Command::Edit { task, description })
}
