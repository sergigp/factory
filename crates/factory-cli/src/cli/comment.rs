use super::client::Client;
use super::error::CliError;
use factory_core::api::command::{Command, CommentOutcomeInput};
use factory_core::views::comment_view::CommentView;

pub fn run(
    client: &Client,
    task: String,
    comment: String,
    outcome: CommentOutcomeInput,
) -> Result<CommentView, CliError> {
    client.execute(Command::Comment {
        task,
        comment,
        outcome,
    })
}
