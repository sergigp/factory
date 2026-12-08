use serde::{Deserialize, Serialize};

/// Every verb that reads the factory's state without changing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Query {
    /// Every project the factory is set up for. Needs no project.
    Projects,
    /// The configuration in effect for the project.
    Config,
    /// The project's tasks; with `waiting`, only those whose next move is a
    /// human's.
    List { waiting: bool },
    /// The tasks of every project. Needs no project, and refuses a named
    /// one.
    ListAll { waiting: bool },
    /// A task and the commands that are legal for it now.
    Status { task: String },
    /// Everything that happened to a task, oldest first.
    History { task: String },
    /// The gate of the task's current phase, checked without moving the
    /// task.
    Gate { task: String },
    /// What the agent of the task's current phase is told.
    Instructions { task: String },
    /// What a task asked; with `open`, only what waits for a human.
    QuestionList { task: String, open: bool },
    /// A task's findings; with `markdown`, as the verification report that
    /// goes in the pull request.
    FindingList { task: String, markdown: bool },
    /// The files of a task's plan, as they are in its worktree now.
    Plan { task: String },
    /// What happened to a task and what the factory did with it, oldest
    /// first.
    Timeline { task: String },
    /// The logs of a task's agent sessions, without their content.
    Logs { task: String },
    /// What one agent session of a task printed, by the log's name.
    Log { task: String, name: String },
    /// The log of a task to follow: the one named, or else the one of the
    /// session at work, or else the newest. Not a CLI verb.
    FollowedLog { task: String, name: Option<String> },
    /// One image of a task, by its attachment name.
    Attachment { task: String, name: String },
    /// The comments of a task's pull request, with their outcomes.
    Comments { task: String },
    /// Every task's timeline entries, newest first, a page at a time.
    Activity {
        before: Option<String>,
        limit: Option<u32>,
    },
    /// The project's archived tasks, newest closed first, a page at a time.
    Archive {
        search: Option<String>,
        outcome: Option<String>,
        sort: Option<String>,
        offset: Option<u32>,
        limit: Option<u32>,
    },
    /// The project's archive stats over the last 30 days.
    ArchiveStats,
}
