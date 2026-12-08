use super::outcome::Outcome;
use super::phase::Phase;
use super::route_kind::RouteKind;
use super::task_slug::TaskSlug;
use crate::domain::finding::finding_id::FindingId;

/// A move that is legal for a task right now, with what whoever makes it
/// needs to know. How it is typed is up to the adapter that shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextStep {
    /// Answer a blocked task.
    Answer(TaskSlug),
    /// Decide each finding that waits for a human: fix, leave or plan.
    DecideFindings {
        slug: TaskSlug,
        findings: Vec<FindingId>,
    },
    /// Plan a task in the backlog.
    Plan(TaskSlug),
    /// Start the build of a planned task.
    Build(TaskSlug),
    /// Send a planned task back with feedback.
    Feedback(TaskSlug),
    /// Approve a task in review on the human route.
    Approve(TaskSlug),
    /// Put a task in review on the given route.
    Route { slug: TaskSlug, kind: RouteKind },
    /// Move a task whose phase has an outcome on.
    Advance(TaskSlug),
    /// Give a review comment an outcome, in revise.
    Comment(TaskSlug),
    /// Report the outcome of the phase's work.
    Report {
        slug: TaskSlug,
        phase: Phase,
        outcome: Outcome,
    },
}
