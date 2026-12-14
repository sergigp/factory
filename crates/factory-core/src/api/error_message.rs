//! The messages of the domain's errors as people read them: the domain
//! says what went wrong, and here the command or flag that helps is added.

use crate::domain::finding::errors::FindingError;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::project::errors::ProjectError;
use crate::domain::question::question_id::QuestionId;
use crate::domain::review_comment::errors::CommentError;
use crate::domain::task::errors::{AnswerError, CANCEL_REMEDY, TaskError};
use crate::domain::task::next_step::NextStep;
use crate::domain::task::task_slug::TaskSlug;
use crate::views::next_step_view::next_step_command;

const INIT_HINT: &str = "run `factory init`";

pub fn task_error_message(error: &TaskError) -> String {
    match error {
        TaskError::NoOutcomeReported(_) => format!("{error}; run `factory report` first"),
        TaskError::MissingReason(_) => format!("{error}; pass --reason"),
        TaskError::PullRequestNotMerged(slug) => {
            format!("{error}, or drop the task with `factory cancel {slug}`")
        }
        TaskError::NotInitialised => format!("{error}; {INIT_HINT}"),
        TaskError::WorkWouldBeLost {
            remedy: CANCEL_REMEDY,
            ..
        } => format!("{error} or pass --force"),
        other => other.to_string(),
    }
}

/// A refused cancel as the problem it leaves the task: the message the
/// refusal answers with, an infrastructure failure with its causes.
pub fn refusal_message(error: &TaskError) -> String {
    match error {
        TaskError::Infrastructure(cause) => format!("{cause:#}"),
        other => task_error_message(other),
    }
}

pub fn answer_error_message(error: &AnswerError) -> String {
    match error {
        AnswerError::DecisionsPending { slug, findings } => {
            let step = NextStep::DecideFindings {
                slug: slug.clone(),
                findings: findings.clone(),
            };
            format!("{error}: {}", next_step_command(&step))
        }
        AnswerError::QuestionsPending { slug, questions } => {
            format!("{error}: {}", answer_command(slug, questions))
        }
        other => other.to_string(),
    }
}

pub fn finding_error_message(error: &FindingError) -> String {
    match error {
        FindingError::MissingAssessment => {
            "a finding that needs a decision must come with --risk and --recommendation".to_string()
        }
        other => other.to_string(),
    }
}

pub fn comment_error_message(error: &CommentError) -> String {
    match error {
        CommentError::MissingQuestion => "a question outcome needs --question <id>".to_string(),
        CommentError::MissingFinding => "a finding outcome needs --finding <id>".to_string(),
        other => other.to_string(),
    }
}

pub fn project_error_message(error: &ProjectError) -> String {
    match error {
        ProjectError::NotFound(_) => {
            format!("{error}; `factory projects` lists the projects the factory is set up for")
        }
        ProjectError::NotInRepository(_) => format!(
            "{error}; pass --project <name> (see `factory projects`) or cd into a repository"
        ),
        other => other.to_string(),
    }
}

pub fn playbook_error_message(error: &PlaybookError) -> String {
    match error {
        PlaybookError::NotInitialised => format!("{error}; {INIT_HINT}"),
        other => other.to_string(),
    }
}

/// `factory answer <slug> Q1=<answer> Q2=<answer>`.
fn answer_command(slug: &TaskSlug, questions: &[QuestionId]) -> String {
    let answers: Vec<String> = questions
        .iter()
        .map(|id| format!("{id}=<answer>"))
        .collect();
    format!("factory answer {slug} {}", answers.join(" "))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::finding::finding_id::FindingId;
    use crate::domain::task::outcome::Outcome;
    use crate::domain::task::phase::Phase;
    use crate::test_support::slug;

    #[test]
    fn it_should_add_the_command_that_helps_to_a_task_error() {
        let messages = [
            TaskError::NoOutcomeReported(Phase::Building),
            TaskError::MissingReason(Outcome::NeedsHuman),
            TaskError::PullRequestNotMerged(slug()),
            TaskError::NotInitialised,
            TaskError::WorkWouldBeLost {
                files: 3,
                remedy: CANCEL_REMEDY,
            },
            TaskError::NotBlocked,
        ]
        .map(|error| task_error_message(&error));

        assert_eq!(
            messages,
            [
                "no outcome reported in building; run `factory report` first",
                "a needs-human report needs a reason; pass --reason",
                "the pull request of 'add-due-dates' is not merged; merge it first, or drop the \
                 task with `factory cancel add-due-dates`",
                "the factory is not initialised in this repository; run `factory init`",
                "the task's worktree has 3 uncommitted file(s) that would be lost; commit them or \
                 pass --force",
                "task is not blocked",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_add_the_answer_that_resumes_the_task_to_an_answer_error() {
        let messages = [
            AnswerError::DecisionsPending {
                slug: slug(),
                findings: vec![FindingId::new("F1").unwrap(), FindingId::new("F2").unwrap()],
            },
            AnswerError::QuestionsPending {
                slug: slug(),
                questions: vec![
                    QuestionId::new("Q1").unwrap(),
                    QuestionId::new("Q3").unwrap(),
                ],
            },
        ]
        .map(|error| answer_error_message(&error));

        assert_eq!(
            messages,
            [
                "F1, F2 wait(s) for a decision: factory answer add-due-dates F1=<fix|leave|plan|amend> \
                 F2=<fix|leave|plan|amend>",
                "Q1, Q3 wait(s) for an answer: factory answer add-due-dates Q1=<answer> \
                 Q3=<answer>",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_name_the_flags_a_finding_or_a_comment_misses() {
        let messages = [
            finding_error_message(&FindingError::MissingAssessment),
            comment_error_message(&CommentError::MissingQuestion),
            comment_error_message(&CommentError::MissingFinding),
        ];

        assert_eq!(
            messages,
            [
                "a finding that needs a decision must come with --risk and --recommendation",
                "a question outcome needs --question <id>",
                "a finding outcome needs --finding <id>",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_say_how_to_pick_a_project() {
        let messages = [
            ProjectError::NotFound("api".to_string()),
            ProjectError::NotInRepository(PathBuf::from("/tmp")),
        ]
        .map(|error| project_error_message(&error));

        assert_eq!(
            messages,
            [
                "project 'api' not found; `factory projects` lists the projects the factory is \
                 set up for",
                "not inside a git repository: /tmp; pass --project <name> (see `factory \
                 projects`) or cd into a repository",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn it_should_say_how_to_initialise_the_factory_for_a_playbook() {
        assert_eq!(
            playbook_error_message(&PlaybookError::NotInitialised),
            "the factory is not initialised in this repository; run `factory init`"
        );
    }
}
