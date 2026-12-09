use std::fmt;

use serde::Serialize;

use super::client::Client;
use super::error::CliError;
use super::outcome_line::name_of;
use factory_core::api::query::Query;
use factory_core::domain::shared::error_code::ErrorCode;
use factory_core::views::comment_view::CommentListView;
use factory_core::views::finding_view::FindingListView;
use factory_core::views::plan_view::PlanView;
use factory_core::views::question_view::{QuestionListView, QuestionView};
use factory_core::views::task_view::TaskView;

/// A document of a task, printed as Markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doc {
    Request,
    Proposal,
    Design,
    Specs,
    Tasks,
    Questions,
    Findings,
    Pr,
}

const DOCS: [Doc; 8] = [
    Doc::Request,
    Doc::Proposal,
    Doc::Design,
    Doc::Specs,
    Doc::Tasks,
    Doc::Questions,
    Doc::Findings,
    Doc::Pr,
];

/// A document as `show` prints it, and as `--json` says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShowView {
    pub task: String,
    pub doc: String,
    pub markdown: String,
}

impl fmt::Display for ShowView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.markdown)?;
        if !self.markdown.ends_with('\n') {
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Doc {
    pub fn parse(name: &str) -> Result<Self, CliError> {
        DOCS.into_iter()
            .find(|doc| doc.name() == name)
            .ok_or_else(|| {
                let names: Vec<&str> = DOCS.iter().map(Doc::name).collect();
                CliError::new(
                    ErrorCode::InvalidInput,
                    format!(
                        "unknown document '{name}'; expected one of: {}",
                        names.join(", ")
                    ),
                )
            })
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Proposal => "proposal",
            Self::Design => "design",
            Self::Specs => "specs",
            Self::Tasks => "tasks",
            Self::Questions => "questions",
            Self::Findings => "findings",
            Self::Pr => "pr",
        }
    }
}

/// What the task has of each document.
struct Material {
    task: TaskView,
    plan: PlanView,
    questions: QuestionListView,
    findings: FindingListView,
}

impl Material {
    fn read(client: &Client, task: &str) -> Result<Self, CliError> {
        Ok(Self {
            task: client.query(Query::Status {
                task: task.to_string(),
            })?,
            plan: client.query(Query::Plan {
                task: task.to_string(),
            })?,
            questions: client.query(Query::QuestionList {
                task: task.to_string(),
                open: false,
            })?,
            findings: client.query(Query::FindingList {
                task: task.to_string(),
                markdown: true,
            })?,
        })
    }

    fn plan_file(&self, name: &str) -> Option<&str> {
        self.plan
            .files
            .iter()
            .find(|file| file.path == name)
            .map(|file| file.content.as_str())
    }

    fn specs(&self) -> Vec<(&str, &str)> {
        self.plan
            .files
            .iter()
            .filter(|file| file.path.starts_with("specs/") && file.path.ends_with("spec.md"))
            .map(|file| (file.path.as_str(), file.content.as_str()))
            .collect()
    }

    fn has(&self, doc: Doc) -> bool {
        match doc {
            Doc::Request => true,
            Doc::Proposal => self.plan_file("proposal.md").is_some(),
            Doc::Design => self.plan_file("design.md").is_some(),
            Doc::Tasks => self.plan_file("tasks.md").is_some(),
            Doc::Specs => !self.specs().is_empty(),
            Doc::Questions => !self.questions.questions.is_empty(),
            Doc::Findings => !self.findings.findings.is_empty(),
            Doc::Pr => self.task.pull_request_url.is_some(),
        }
    }
}

/// The documents the task has, in the order above.
pub fn available(client: &Client, task: &str) -> Result<Vec<Doc>, CliError> {
    let material = Material::read(client, task)?;
    Ok(DOCS.into_iter().filter(|doc| material.has(*doc)).collect())
}

pub fn run(client: &Client, task: String, doc: Doc) -> Result<ShowView, CliError> {
    let material = Material::read(client, &task)?;
    if !material.has(doc) {
        return Err(CliError::new(
            ErrorCode::NotFound,
            format!("{} has no {}", name_of(&material.task), doc.name()),
        ));
    }
    let markdown = match doc {
        Doc::Request => material.task.description,
        Doc::Proposal => plan_text(&material, "proposal.md"),
        Doc::Design => plan_text(&material, "design.md"),
        Doc::Tasks => plan_text(&material, "tasks.md"),
        Doc::Specs => material
            .specs()
            .iter()
            .map(|(path, content)| format!("# {path}\n\n{content}"))
            .collect::<Vec<_>>()
            .join("\n"),
        Doc::Questions => questions_markdown(&material.questions.questions),
        Doc::Findings => material.findings.to_string(),
        Doc::Pr => {
            let comments: CommentListView = client.query(Query::Comments { task })?;
            pull_request_markdown(&material.task, &comments)
        }
    };
    Ok(ShowView {
        task: material.task.slug,
        doc: doc.name().to_string(),
        markdown,
    })
}

fn plan_text(material: &Material, name: &str) -> String {
    material.plan_file(name).unwrap_or_default().to_string()
}

fn questions_markdown(questions: &[QuestionView]) -> String {
    questions
        .iter()
        .map(|question| {
            let mut text = format!(
                "## {} ({})\n\n{}\n",
                question.id, question.status, question.question
            );
            if let Some(context) = &question.context {
                text.push_str(&format!("\nWhy: {context}\n"));
            }
            if !question.options.is_empty() {
                text.push('\n');
            }
            for option in &question.options {
                let mark = if option.key == question.recommendation {
                    " (recommended)"
                } else {
                    ""
                };
                text.push_str(&format!("- {}) {}{mark}\n", option.key, option.text));
            }
            match &question.answer {
                Some(answer) => text.push_str(&format!("\nAnswer: {answer}\n")),
                None => text.push_str(&format!("\nRecommended: {}\n", question.recommendation)),
            }
            text
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn pull_request_markdown(task: &TaskView, comments: &CommentListView) -> String {
    let mut text = format!("{}\n", task.pull_request_url.as_deref().unwrap_or_default());
    for comment in &comments.comments {
        let place = match (&comment.path, comment.line) {
            (Some(path), Some(line)) => format!(" · {path}:{line}"),
            (Some(path), None) => format!(" · {path}"),
            _ => String::new(),
        };
        text.push_str(&format!(
            "\n## {}{place}\n\n{}\n",
            comment.author, comment.body
        ));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::test_support::{
        SLUG, client, config_repository, finding, finding_repository, numbered, question,
        question_repository, some_config, task_in, task_repository,
    };
    use factory_core::domain::config::factory_config::FactoryConfig;
    use factory_core::domain::config::phase_config::PhaseConfig;
    use factory_core::domain::finding::finding_status::FindingStatus;
    use factory_core::domain::question::question::Question;
    use factory_core::domain::question::question_status::QuestionStatus;
    use factory_core::domain::review_comment::comment_author::CommentAuthor;
    use factory_core::domain::review_comment::comment_id::CommentId;
    use factory_core::domain::review_comment::review_comment::ReviewComment;
    use factory_core::domain::task::phase::Phase;
    use factory_core::domain::task::task::Task;
    use factory_core::infrastructure::repositories::file_comment_repository::{
        CommentRepository, FileCommentRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::test_support::{now, slug};

    #[test]
    fn it_should_show_the_request() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Backlog)]);

        assert_eq!(shown(&dir, Doc::Request), Ok("Add due dates\n".to_string()));
    }

    #[test]
    fn it_should_show_a_plan_file() {
        let dir = TestFactoryDir::new();
        with_plan(
            &dir,
            &[
                ("proposal.md", "# Why\n"),
                ("design.md", "# How\n"),
                ("tasks.md", "- [ ] one\n"),
            ],
        );

        assert_eq!(
            [Doc::Proposal, Doc::Design, Doc::Tasks].map(|doc| shown(&dir, doc).unwrap()),
            ["# Why\n", "# How\n", "- [ ] one\n"]
        );
    }

    #[test]
    fn it_should_show_every_spec_under_its_path() {
        let dir = TestFactoryDir::new();
        with_plan(
            &dir,
            &[
                ("specs/cli/spec.md", "## cli\n"),
                ("specs/http/spec.md", "## http\n"),
                ("specs/notes.md", "ignored\n"),
            ],
        );

        assert_eq!(
            shown(&dir, Doc::Specs),
            Ok("# specs/cli/spec.md\n\n## cli\n\n# specs/http/spec.md\n\n## http\n".to_string())
        );
    }

    #[test]
    fn it_should_show_the_questions_as_markdown() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Planning)]);
        question_repository(
            &dir,
            &[Question {
                answer: Some("b".to_string()),
                ..question("Q1", QuestionStatus::Answered)
            }],
        );

        assert_eq!(
            shown(&dir, Doc::Questions),
            Ok("## Q1 (answered)\n\n\
                What happens to a todo that is already done?\n\n\
                Why: It decides the exit code scripts rely on.\n\n\
                - a) no-op, exit 0 (recommended)\n\
                - b) error, exit 1\n\n\
                Answer: b\n"
                .to_string())
        );
    }

    #[test]
    fn it_should_show_the_findings_report() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[task_in(Phase::Verification)]);
        finding_repository(&dir, &[finding("F1", FindingStatus::Fixed)]);

        let report = shown(&dir, Doc::Findings).unwrap();

        assert_eq!(
            report,
            "## Verification\n\
             \n\
             1 finding, none open.\n\
             \n\
             | | Severity | Category | Where | Finding | Status |\n\
             |---|---|---|---|---|---|\n\
             | F1 | high | correctness | `src/todo.rs:42` | done flag not persisted on error | fixed |\n"
        );
    }

    #[test]
    fn it_should_show_the_pull_request_and_its_comments() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(
            &dir,
            &[Task {
                pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
                ..task_in(Phase::Review)
            }],
        );
        FileCommentRepository::new(dir.paths())
            .insert(
                &slug(),
                &ReviewComment {
                    id: CommentId::new("r12").unwrap(),
                    author: CommentAuthor {
                        login: "ana".to_string(),
                        bot: false,
                    },
                    path: Some("src/x.rs".to_string()),
                    line: Some(4),
                    body: "rename this".to_string(),
                    created_at: now(),
                    from_factory: false,
                    round: None,
                    outcome: None,
                },
            )
            .unwrap();

        assert_eq!(
            shown(&dir, Doc::Pr),
            Ok(
                "https://github.com/o/r/pull/41\n\n## ana · src/x.rs:4\n\nrename this\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_show_a_comment_on_a_file_without_a_line() {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        task_repository(
            &dir,
            &[Task {
                pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
                ..task_in(Phase::Review)
            }],
        );
        FileCommentRepository::new(dir.paths())
            .insert(
                &slug(),
                &ReviewComment {
                    id: CommentId::new("r12").unwrap(),
                    author: CommentAuthor {
                        login: "ana".to_string(),
                        bot: false,
                    },
                    path: Some("src/x.rs".to_string()),
                    line: None,
                    body: "split this file".to_string(),
                    created_at: now(),
                    from_factory: false,
                    round: None,
                    outcome: None,
                },
            )
            .unwrap();

        assert_eq!(
            shown(&dir, Doc::Pr),
            Ok(
                "https://github.com/o/r/pull/41\n\n## ana · src/x.rs\n\nsplit this file\n"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_list_only_the_documents_the_task_has() {
        let dir = TestFactoryDir::new();
        with_plan(&dir, &[("proposal.md", "# Why\n")]);

        assert_eq!(
            available(&client(&dir), SLUG),
            Ok(vec![Doc::Request, Doc::Proposal])
        );
    }

    #[test]
    fn it_should_fail_to_show_a_document_the_task_does_not_have() {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &[numbered(task_in(Phase::Backlog), 29)]);

        assert_eq!(
            shown(&dir, Doc::Design),
            Err(CliError::new(ErrorCode::NotFound, "#29 has no design"))
        );
    }

    #[test]
    fn it_should_fail_to_show_an_unknown_document() {
        assert_eq!(
            Doc::parse("notes"),
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "unknown document 'notes'; expected one of: request, proposal, design, specs, \
                 tasks, questions, findings, pr"
            ))
        );
    }

    /// Task 29 with a plan whose files are `files`.
    fn with_plan(dir: &TestFactoryDir, files: &[(&str, &str)]) {
        let worktree = dir.paths().root().join("worktree");
        let plan = worktree.join("openspec/changes/add-due-dates");
        for (path, content) in files {
            std::fs::create_dir_all(plan.join(path).parent().unwrap()).unwrap();
            std::fs::write(plan.join(path), content).unwrap();
        }
        config_repository(
            dir,
            &FactoryConfig {
                planning: PhaseConfig {
                    plan: Some("openspec/changes/{task}".to_string()),
                    ..PhaseConfig::default()
                },
                ..some_config()
            },
        );
        task_repository(
            dir,
            &[numbered(
                Task {
                    worktree_path: Some(worktree.display().to_string()),
                    ..task_in(Phase::Planning)
                },
                29,
            )],
        );
    }

    fn shown(dir: &TestFactoryDir, doc: Doc) -> Result<String, CliError> {
        run(&client(dir), SLUG.to_string(), doc).map(|view| view.to_string())
    }
}
