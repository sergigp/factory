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
        Doc::Request => material.task.description.clone(),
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
