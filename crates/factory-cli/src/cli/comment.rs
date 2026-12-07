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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{SLUG, client, now, slug, task_in, task_repository};
    use factory_core::domain::review_comment::comment_author::CommentAuthor;
    use factory_core::domain::review_comment::comment_id::CommentId;
    use factory_core::domain::review_comment::comment_outcome::CommentOutcome;
    use factory_core::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
    use factory_core::domain::review_comment::review_comment::ReviewComment;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_comment_repository::{
        CommentRepository, FileCommentRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::views::comment_view::CommentOutcomeView;

    #[test]
    fn it_should_record_the_outcome_of_a_comment() {
        let dir = TestFactoryDir::new();
        task_repository(
            &dir,
            &[Task {
                revise_rounds: 1,
                ..task_in(Phase::Revise)
            }],
        );
        let comments = FileCommentRepository::new(dir.paths());
        comments.insert(&slug(), &handed("r12")).unwrap();

        let response = run(
            &client(&dir),
            SLUG.to_string(),
            "r12".to_string(),
            CommentOutcomeInput {
                outcome: "done".to_string(),
                note: "renamed".to_string(),
                reply: None,
                finding: None,
                question: None,
            },
        );

        let outcome = CommentOutcomeView {
            kind: "done".to_string(),
            note: "renamed".to_string(),
            finding: None,
            question: None,
            follow_up: None,
            reply: None,
        };
        let stored = handed("r12").answered(CommentOutcome {
            kind: CommentOutcomeKind::Done,
            note: "renamed".to_string(),
            finding: None,
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        });
        assert_eq!(
            (
                response.map(|view| view.outcome),
                comments.list(&slug()).unwrap()
            ),
            (Ok(Some(outcome)), vec![stored])
        );
    }

    /// A comment of alice handed to the first revise round.
    fn handed(id: &str) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: "alice".to_string(),
                bot: false,
            },
            path: None,
            line: None,
            body: "rename this".to_string(),
            created_at: now(),
            from_factory: false,
            round: Some(1),
            outcome: None,
        }
    }
}
