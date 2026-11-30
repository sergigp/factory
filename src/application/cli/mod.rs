use clap::{Parser, Subcommand};

pub mod add;
pub mod advance;
pub mod answer;
pub mod approve;
pub mod cancel;
pub mod config;
pub mod error;
pub mod feedback;
pub mod gate;
pub mod gate_view;
pub mod history;
pub mod init;
pub mod list;
pub mod plan;
pub mod remove;
pub mod report;
pub mod status;
pub mod task_view;
#[cfg(test)]
pub mod test_support;

/// Moves tasks through the phases of a software factory.
///
/// The factory owns task state, transitions, gates and round caps. Agents do
/// the work of a phase and report its outcome; the factory decides whether
/// the task may move.
#[derive(Debug, Parser)]
#[command(name = "factory", version)]
pub struct Cli {
    /// Print the result as JSON.
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Set the factory up for this repository. Nothing is written inside it.
    Init,
    /// Show the configuration in effect for this repository.
    Config,
    /// Capture a task in the backlog.
    Add {
        /// What is wanted, in your own words.
        description: String,
        /// Name for the task, its branch and its OpenSpec change. Derived
        /// from the description when omitted.
        #[arg(long)]
        slug: Option<String>,
    },
    /// List every task with its phase.
    List {
        /// Only the tasks whose next move is yours: in the backlog, with a
        /// plan to judge, or needing a human.
        #[arg(long)]
        waiting: bool,
    },
    /// Show a task and the commands that are legal for it now.
    Status { task: String },
    /// Show everything that happened to a task, oldest first.
    History { task: String },
    /// Move a backlog task to planning: create its worktree and branch.
    Plan { task: String },
    /// Approve the plan of a task that is ready for development.
    Approve { task: String },
    /// Send the plan of a task back to planning with feedback.
    Feedback { task: String, text: String },
    /// Record the outcome of the task's current phase.
    Report {
        task: String,
        /// done, plan-gap, needs-human, review-approved, changes-requested or
        /// deploy-detected.
        outcome: String,
        /// Why. Required for needs-human, plan-gap and changes-requested.
        #[arg(long)]
        reason: Option<String>,
        /// Act on the outcome at once, as `factory advance` would.
        #[arg(long)]
        advance: bool,
    },
    /// Check the gate of the task's current phase without moving the task.
    Gate { task: String },
    /// Act on the reported outcome: check the gate and move the task.
    Advance { task: String },
    /// Answer a task that needs a human, so it resumes in its phase.
    Answer { task: String, text: Option<String> },
    /// Cancel a task: close its pull request and remove its worktree. The
    /// branch is kept.
    Cancel {
        task: String,
        /// Discard uncommitted files in the task's worktree.
        #[arg(long)]
        force: bool,
    },
    /// Delete the record of a backlog, cancelled or deployed task.
    Remove { task: String },
}
