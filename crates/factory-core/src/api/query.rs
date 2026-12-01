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
}
