use serde::{Deserialize, Serialize};

/// Every verb that changes the factory's state, with what it needs. Text is
/// taken as it was typed: the API validates it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Command {
    /// Set the factory up for the repository that contains the selector's
    /// directory. The selector's project name is ignored.
    Init,
    /// Capture a task in the backlog. The slug is derived from the
    /// description when it is not given.
    Add {
        description: String,
        slug: Option<String>,
        /// Whether its plan goes to building without approval.
        #[serde(default)]
        auto_build: bool,
    },
    /// Move a backlog task to planning.
    Plan { task: String },
    /// Approve the plan of a task, which moves it to building.
    Build { task: String },
    /// Send the plan of a task back to planning with feedback.
    Feedback { task: String, text: String },
    /// Answer a blocked task: its questions, the findings that wait for a
    /// decision, and anything else as a comment.
    Answer {
        task: String,
        answers: Vec<QuestionAnswer>,
        decisions: Vec<FindingDecision>,
        comment: Option<String>,
    },
    /// Close a published task once its pull request is merged.
    Close { task: String },
    /// Cancel a task. `force` discards uncommitted files in its worktree.
    Cancel { task: String, force: bool },
    /// Delete the record of a backlog, closed or cancelled task.
    Remove { task: String },
    /// Say how the task's current phase ended.
    Report {
        task: String,
        /// done, plan-gap or needs-human.
        outcome: String,
        reason: Option<String>,
        /// The pull request's risk, with done in publishing or revise.
        #[serde(default)]
        risk: RiskInput,
    },
    /// Read the pull request of a task in review or merging and act on it.
    Watch { task: String },
    /// Record what a revise agent did with a comment of the pull request.
    Comment {
        task: String,
        comment: String,
        outcome: CommentOutcomeInput,
    },
    /// Set the merge route of a task: auto or human.
    Route {
        task: String,
        route: String,
        reason: Option<String>,
    },
    /// Approve the pull request of a task in review with an `/approve` comment.
    Approve { task: String },
    /// Act on the reported outcome: check the gate and move the task.
    Advance { task: String },
    /// Ask a human something.
    QuestionAdd {
        task: String,
        question: QuestionInput,
    },
    /// Record a finding of verification.
    FindingAdd { task: String, finding: FindingInput },
    /// Mark findings a human decided to fix, or plan gaps the plan now covers, as fixed.
    FindingFixed { task: String, ids: Vec<String> },
    /// Numbers the project's tasks stored without a number. Not a CLI verb.
    NumberTasks,
    /// Fills the usage of the project's tasks stored without one. Not a CLI verb.
    BackfillUsage,
    /// Give a task a short title made by the title agent, unless it has one.
    Title { task: String },
    /// Rewrite the description of a backlog task. Its title is made again.
    Edit { task: String, description: String },
    /// Attach an image to a task: the name it was given, its media type
    /// as typed, its bytes.
    Attach {
        task: String,
        name: String,
        media_type: String,
        content: Vec<u8>,
    },
    /// Remove an image of a backlog task, by its name.
    Detach { task: String, name: String },
}

impl Command {
    /// The task the command acts on, as it was typed. `init` has none, and
    /// `add` names its task only once it is created.
    pub fn task(&self) -> Option<&str> {
        match self {
            Self::Init | Self::Add { .. } | Self::NumberTasks | Self::BackfillUsage => None,
            Self::Plan { task }
            | Self::Build { task }
            | Self::Feedback { task, .. }
            | Self::Answer { task, .. }
            | Self::Close { task }
            | Self::Cancel { task, .. }
            | Self::Remove { task }
            | Self::Report { task, .. }
            | Self::Advance { task }
            | Self::QuestionAdd { task, .. }
            | Self::FindingAdd { task, .. }
            | Self::FindingFixed { task, .. }
            | Self::Title { task }
            | Self::Edit { task, .. }
            | Self::Attach { task, .. }
            | Self::Detach { task, .. }
            | Self::Watch { task }
            | Self::Comment { task, .. }
            | Self::Route { task, .. }
            | Self::Approve { task } => Some(task),
        }
    }

    /// Whether the title agent titles the task again once the command
    /// succeeds: a task that was just captured, or whose description was
    /// rewritten.
    pub fn retitles(&self) -> bool {
        matches!(self, Self::Add { .. } | Self::Edit { .. })
    }
}

/// The risk flags of `factory report`, as typed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskInput {
    pub complexity: Option<String>,
    pub complexity_reason: Option<String>,
    pub deploy_steps: bool,
    pub manual_rollback: bool,
}

/// The outcome of a comment as a revise agent records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentOutcomeInput {
    /// done, question, follow-up or finding.
    pub outcome: String,
    pub note: String,
    pub reply: Option<String>,
    pub finding: Option<String>,
    pub question: Option<String>,
}

/// The answer to one question, by the question's id (`Q1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionAnswer {
    pub question: String,
    pub answer: String,
}

/// The decision on one finding, by the finding's id (`F2`): fix, leave or
/// plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingDecision {
    pub finding: String,
    pub decision: String,
}

/// A question as an agent asks it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionInput {
    pub question: String,
    pub context: Option<String>,
    /// The answers offered, in order. Empty for an open-ended question.
    pub options: Vec<String>,
    pub recommendation: String,
}

/// A finding as an agent describes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingInput {
    /// critical, high, medium or low.
    pub severity: String,
    /// plan, conventions, correctness or tests.
    pub category: String,
    pub location: String,
    pub summary: String,
    /// fixed, needs-decision, plan-gap or left.
    pub status: String,
    pub risk: Option<String>,
    /// fix, leave, plan or amend.
    pub recommendation: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_retitle_a_task_only_once_it_is_added_or_edited() {
        let commands = [
            Command::Add {
                description: "Add due dates".to_string(),
                slug: None,
                auto_build: false,
            },
            Command::Edit {
                task: "add-due-dates".to_string(),
                description: "Add due dates to tasks".to_string(),
            },
            Command::Title {
                task: "add-due-dates".to_string(),
            },
            Command::Plan {
                task: "add-due-dates".to_string(),
            },
        ];

        let retitled = commands.each_ref().map(Command::retitles);

        assert_eq!(retitled, [true, true, false, false]);
    }

    #[test]
    fn it_should_name_the_task_of_a_command_only_if_it_has_one() {
        let commands = [
            Command::Init,
            Command::Add {
                description: "Add due dates".to_string(),
                slug: None,
                auto_build: false,
            },
            Command::Watch {
                task: "add-due-dates".to_string(),
            },
            Command::Route {
                task: "add-due-dates".to_string(),
                route: "human".to_string(),
                reason: None,
            },
            Command::Approve {
                task: "add-due-dates".to_string(),
            },
        ];

        let named = commands.each_ref().map(Command::task);

        assert_eq!(
            named,
            [
                None,
                None,
                Some("add-due-dates"),
                Some("add-due-dates"),
                Some("add-due-dates")
            ]
        );
    }
}
