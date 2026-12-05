use super::client::Client;
use super::error::CliError;
use factory_core::api::query::Query;
use factory_core::views::comment_view::CommentListView;

pub fn run(client: &Client, task: String) -> Result<CommentListView, CliError> {
    client.query(Query::Comments { task })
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
    use factory_core::infrastructure::repositories::file_comment_repository::{
        CommentRepository, FileCommentRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_print_each_comment_with_its_outcome() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Revise)]);
        let answered = ReviewComment {
            path: Some("src/todo.rs".to_string()),
            line: Some(42),
            outcome: Some(CommentOutcome {
                kind: CommentOutcomeKind::Done,
                note: "renamed".to_string(),
                finding: None,
                question: None,
                follow_up: None,
                reply: None,
                at: now(),
            }),
            ..comment("r12", "alice", false)
        };
        let waiting = ReviewComment {
            body: "and add a test\nfor overdue".to_string(),
            ..comment("c7", "ci-bot", true)
        };
        let reply = ReviewComment {
            from_factory: true,
            ..comment("c8", "factory", false)
        };
        let comments = FileCommentRepository::new(dir.paths());
        for stored in [&answered, &waiting, &reply] {
            comments.insert(&slug(), stored).unwrap();
        }

        let response = run(&client(&dir), SLUG.to_string()).map(|list| list.to_string());

        assert_eq!(
            response,
            Ok("r12  alice  src/todo.rs:42  done: renamed\n\
                \x20 rename this\n\
                c7  ci-bot (bot)  waiting\n\
                \x20 and add a test\n\
                \x20 for overdue\n"
                .to_string())
        );
    }

    fn comment(id: &str, login: &str, bot: bool) -> ReviewComment {
        ReviewComment {
            id: CommentId::new(id).unwrap(),
            author: CommentAuthor {
                login: login.to_string(),
                bot,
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
