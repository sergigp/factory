use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::task::errors::TaskError;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_slug::TaskSlug;
use crate::infrastructure::repositories::file_comment_repository::CommentRepository;
use crate::infrastructure::repositories::file_green_gate_repository::GreenGateRepository;

const PLANNING: &str = include_str!("../../../../../prompts/plan.md");
const BUILDING: &str = include_str!("../../../../../prompts/build.md");
const VERIFICATION: &str = include_str!("../../../../../prompts/verify.md");
const PUBLISHING: &str = include_str!("../../../../../prompts/publish.md");
const REVISE: &str = include_str!("../../../../../prompts/revise.md");

#[derive(Clone)]
pub struct PhaseInstructions {
    finder: TaskFinder,
    comments: Arc<dyn CommentRepository>,
    green_gates: Arc<dyn GreenGateRepository>,
}

impl PhaseInstructions {
    pub fn new(
        finder: TaskFinder,
        comments: Arc<dyn CommentRepository>,
        green_gates: Arc<dyn GreenGateRepository>,
    ) -> Self {
        Self {
            finder,
            comments,
            green_gates,
        }
    }
}

pub trait PhaseInstructionsApi: Send + Sync {
    /// What the agent of the task's current phase is told: which task it
    /// works on and where, then the phase's prompt. Fails in a phase where
    /// no agent works.
    fn find(&self, slug: &TaskSlug) -> Result<String, TaskError>;
}

impl PhaseInstructionsApi for PhaseInstructions {
    fn find(&self, slug: &TaskSlug) -> Result<String, TaskError> {
        let task = self.finder.find(slug)?;
        let prompt = prompt_for(task.phase).ok_or(TaskError::NoAgentWorks(task.phase))?;
        let round = match task.phase {
            Phase::Revise => self.round(&task)?,
            _ => String::new(),
        };
        let green = self.green_gate_line(&task)?;
        Ok(format!("{}{green}\n{round}{prompt}", brief(&task)))
    }
}

impl PhaseInstructions {
    /// In verification, the commit the suites already passed on, so the
    /// agent need not run them again.
    fn green_gate_line(&self, task: &Task) -> Result<String, TaskError> {
        if task.phase != Phase::Verification {
            return Ok(String::new());
        }
        Ok(self
            .green_gates
            .find(&task.slug)?
            .map(|green| format!("Green gate: {} ({})\n", green.commit, green.phase))
            .unwrap_or_default())
    }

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
            .filter(|comment| !comment.from_factory && comment.round == Some(task.revise_round))
            .map(|comment| format!("{}\n{}\n\n", comment_heading(comment), comment.body))
            .collect();
        Ok(format!(
            "Revise round {}: {reasons}\n\n{comments}",
            task.revise_round
        ))
    }
}

fn prompt_for(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Planning => Some(PLANNING),
        Phase::Building => Some(BUILDING),
        Phase::Verification => Some(VERIFICATION),
        Phase::Publishing => Some(PUBLISHING),
        Phase::Revise => Some(REVISE),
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

/// What the prompt cannot know by itself: which task, and where.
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
