use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;

const PLANNING: &str = include_str!("../../../../../skills/factory-plan/SKILL.md");
const BUILDING: &str = include_str!("../../../../../skills/factory-build/SKILL.md");
const VERIFICATION: &str = include_str!("../../../../../skills/factory-verify/SKILL.md");
const PUBLISHING: &str = include_str!("../../../../../skills/factory-publish/SKILL.md");
const REVISE_SKILL: &str = include_str!("../../../../../skills/factory-revise/SKILL.md");
const FRONTMATTER: &str = "---";

#[derive(Clone)]
pub struct PhaseInstructions {
    finder: TaskFinder,
    comments: Arc<dyn CommentRepository>,
}

impl PhaseInstructions {
    pub fn new(finder: TaskFinder, comments: Arc<dyn CommentRepository>) -> Self {
        Self { finder, comments }
    }
}

pub trait PhaseInstructionsApi: Send + Sync {
    /// What the agent of the task's current phase is told: which task it
    /// works on and where, then the phase's skill, which is the same text an
    /// agent in a conversation follows. Fails in a phase where no agent
    /// works.
    fn find(&self, slug: &TaskSlug) -> Result<String, TaskError>;
}

impl PhaseInstructionsApi for PhaseInstructions {
    fn find(&self, slug: &TaskSlug) -> Result<String, TaskError> {
        let task = self.finder.find(slug)?;
        let skill = skill_for(task.phase).ok_or(TaskError::NoAgentWorks(task.phase))?;
        let round = match task.phase {
            Phase::Revise => self.round(&task)?,
            _ => String::new(),
        };
        Ok(format!(
            "{}\n{round}{}",
            brief(&task),
            without_frontmatter(skill)
        ))
    }
}

impl PhaseInstructions {
    /// The revise round's number and reasons, then each comment handed to
    /// it, each followed by a blank line.
    fn round(&self, task: &Task) -> Result<String, TaskError> {
        let reasons = task
            .revise_reasons
            .iter()
            .map(|reason| reason.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let comments: String = self
            .comments
            .list(&task.slug)?
            .iter()
            .filter(|comment| !comment.from_factory && comment.round == Some(task.revise_rounds))
            .map(|comment| format!("{}\n{}\n\n", comment_heading(comment), comment.body))
            .collect();
        Ok(format!(
            "Revise round {}: {reasons}\n\n{comments}",
            task.revise_rounds
        ))
    }
}

fn skill_for(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Planning => Some(PLANNING),
        Phase::Building => Some(BUILDING),
        Phase::Verification => Some(VERIFICATION),
        Phase::Publishing => Some(PUBLISHING),
        Phase::Revise => Some(REVISE_SKILL),
        Phase::Backlog
        | Phase::ReadyToBuild
        | Phase::Review
        | Phase::Merging
        | Phase::Closed
        | Phase::Cancelled => None,
    }
}

/// `<id> · <author> (person|bot)[ · <path>:<line>]`
fn comment_heading(comment: &ReviewComment) -> String {
    let who = match comment.author.bot {
        true => "bot",
        false => "person",
    };
    let place = match (&comment.path, comment.line) {
        (Some(path), Some(line)) => format!(" · {path}:{line}"),
        (Some(path), None) => format!(" · {path}"),
        (None, _) => String::new(),
    };
    format!(
        "{} · {} ({who}){place}",
        comment.id.as_str(),
        comment.author.login
    )
}

/// What the skill cannot know by itself: which task, and where.
fn brief(task: &Task) -> String {
    let worktree = task.worktree_path.as_deref().unwrap_or("(none)");
    format!(
        "You do the {phase} phase of the factory task `{slug}`. Nobody is present: \
         never ask anything in the conversation and never stop to wait for an answer. \
         Follow the instructions below exactly, and end by reporting the outcome to \
         the factory.\n\nTask: {slug}\nWorktree: {worktree}\n",
        phase = task.phase,
        slug = task.slug,
    )
}

/// A skill file starts with a header for the agent runtime that picks
/// skills; the instructions are what follows it.
fn without_frontmatter(skill: &str) -> &str {
    skill
        .strip_prefix(FRONTMATTER)
        .and_then(|rest| rest.split_once(&format!("\n{FRONTMATTER}\n")))
        .map(|(_, body)| body.trim_start())
        .unwrap_or(skill)
}
