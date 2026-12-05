use std::sync::Arc;

use super::task_finder::{TaskFinder, TaskFinderApi};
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
        Ok(format!("{}\n{}", brief(&task), without_frontmatter(skill)))
    }
}

fn skill_for(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Planning => Some(PLANNING),
        Phase::Building => Some(BUILDING),
        Phase::Verification => Some(VERIFICATION),
        Phase::Publishing => Some(PUBLISHING),
        _ => None,
    }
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
