use clap::{Args, Parser, Subcommand};

pub mod add;
pub mod advance;
pub mod answer;
pub mod approve;
pub mod cancel;
pub mod close;
pub mod config;
pub mod decide;
pub mod error;
pub mod feedback;
pub mod finding_add;
pub mod finding_fixed;
pub mod finding_list;
pub mod gate;
pub mod history;
pub mod init;
pub mod instructions;
pub mod list;
pub mod plan;
pub mod question_add;
pub mod question_list;
pub mod remove;
pub mod report;
pub mod run;
pub mod status;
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
        /// Name for the task, its branch and its plan. Derived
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
    /// Print what the agent of the task's current phase is told.
    Instructions { task: String },
    /// Show everything that happened to a task, oldest first.
    History { task: String },
    /// Move a backlog task to planning: create its worktree and branch.
    Plan {
        task: String,
        /// Go on with the agents' phases at once, as `factory run` would.
        #[arg(long)]
        run: bool,
    },
    /// Approve the plan of a task that is ready for development.
    Approve {
        task: String,
        /// Go on with the agents' phases at once, as `factory run` would.
        #[arg(long)]
        run: bool,
    },
    /// Send the plan of a task back to planning with feedback.
    Feedback {
        task: String,
        text: String,
        /// Go on with the agents' phases at once, as `factory run` would.
        #[arg(long)]
        run: bool,
    },
    /// Record the outcome of the task's current phase.
    Report {
        task: String,
        /// done, plan-gap or needs-human.
        outcome: String,
        /// Why. Required for needs-human and plan-gap.
        #[arg(long)]
        reason: Option<String>,
        /// Act on the outcome at once, as `factory advance` would.
        #[arg(long)]
        advance: bool,
    },
    /// Drive a task for as long as the next move is an agent's: start a
    /// fresh agent for its phase, wait for it, act on what it reported, and
    /// go on with the next phase. Stops when the task waits on you.
    Run { task: String },
    /// Check the gate of the task's current phase without moving the task.
    Gate { task: String },
    /// Act on the reported outcome: check the gate and move the task.
    Advance { task: String },
    /// Answer a task that needs a human, so it resumes in its phase. A
    /// question left unanswered is handed to the agent's recommendation.
    Answer {
        task: String,
        /// Answers to questions by id (`Q1=a`, `Q2="only on weekdays"`), and
        /// anything else as a comment.
        answers: Vec<String>,
        /// Go on with the agents' phases at once, as `factory run` would.
        #[arg(long)]
        run: bool,
    },
    /// Ask a human something, and see what a task asked.
    Question {
        #[command(subcommand)]
        command: QuestionCommands,
    },
    /// Record and follow what verification found in a task.
    Finding {
        #[command(subcommand)]
        command: FindingCommands,
    },
    /// Decide the findings of verification: the ones left for a human, or
    /// one the agent chose to leave. Once none waits for a decision, the
    /// task resumes.
    Decide {
        task: String,
        /// One per finding: `F2=fix`, `F2=leave`, or `F2=plan` when the code is
        /// right and the plan must change. Anything else is a comment for
        /// the agent that resumes.
        #[arg(required = true)]
        decisions: Vec<String>,
        /// Go on with the agents' phases at once, as `factory run` would.
        #[arg(long)]
        run: bool,
    },
    /// Close a published task once its pull request is merged: remove its
    /// worktree and branch.
    Close { task: String },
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

#[derive(Debug, Subcommand)]
pub enum FindingCommands {
    /// Record a finding. The factory gives it the task's next id.
    Add {
        task: String,
        #[command(flatten)]
        finding: FindingArgs,
    },
    /// Mark findings a human decided to fix as fixed.
    Fixed {
        task: String,
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// List a task's findings, the worst first.
    List {
        task: String,
        /// Print the verification report that goes in the pull request.
        #[arg(long)]
        markdown: bool,
    },
}

#[derive(Debug, Clone, Args)]
pub struct FindingArgs {
    /// critical, high, medium or low.
    #[arg(long)]
    pub severity: String,
    /// plan, conventions, correctness or tests.
    #[arg(long)]
    pub category: String,
    /// File and line, like src/todo.rs:42.
    #[arg(long)]
    pub location: String,
    /// The finding in one line.
    #[arg(long)]
    pub summary: String,
    /// fixed, needs-decision, plan-gap or left.
    #[arg(long)]
    pub status: String,
    /// What is at stake: what happens if it is left, and what fixing it would
    /// put at risk. Required with needs-decision.
    #[arg(long)]
    pub risk: Option<String>,
    /// fix, leave or plan (the code is right, the plan must change). Required
    /// with needs-decision.
    #[arg(long)]
    pub recommendation: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum QuestionCommands {
    /// Ask a question. The factory gives it the task's next id. Report
    /// needs-human once every question is asked.
    Add {
        task: String,
        #[command(flatten)]
        question: QuestionArgs,
    },
    /// List what a task asked, with the answers.
    List {
        task: String,
        /// Only the questions that wait for a human.
        #[arg(long)]
        open: bool,
    },
}

#[derive(Debug, Clone, Args)]
pub struct QuestionArgs {
    /// The question.
    #[arg(long)]
    pub question: String,
    /// Why it matters and which decision it unlocks.
    #[arg(long)]
    pub context: Option<String>,
    /// An answer to choose from. Repeat it; options are lettered a, b, c in
    /// the order given. Leave it out for an open-ended question.
    #[arg(long)]
    pub option: Vec<String>,
    /// What you would answer: an option's letter, or your own words for an
    /// open-ended question.
    #[arg(long)]
    pub recommendation: String,
}
