use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

pub mod add;
pub mod advance;
pub mod answer;
pub mod approve;
pub mod attach;
pub mod build;
pub mod cancel;
pub mod client;
pub mod close;
pub mod comment;
pub mod comments;
pub mod config;
pub mod console;
pub mod edit;
pub mod error;
pub mod feedback;
pub mod finding_add;
pub mod finding_fixed;
pub mod finding_list;
pub mod fzf_picker;
pub mod gate;
pub mod heavy;
pub mod history;
pub mod http_transport;
pub mod image_file;
#[cfg(test)]
pub mod in_process_transport;
pub mod init;
pub mod instructions;
pub mod list;
pub mod log;
pub mod outcome_line;
pub mod plan;
pub mod projects;
pub mod question_add;
pub mod question_list;
pub mod relative_time;
pub mod remove;
pub mod report;
pub mod route;
pub mod run;
pub mod scheduler;
pub mod serve;
pub mod server_address;
pub mod show;
pub mod status;
pub mod style;
pub mod task_ref;
pub mod terminal_prompt;
#[cfg(test)]
pub mod test_support;
pub mod transcript;
pub mod transport;
pub mod waiting_label;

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
    /// Act on this project, by its name under `~/.factory/`, instead of
    /// the repository you are in. Works from any directory.
    #[arg(long, global = true, value_name = "NAME")]
    pub project: Option<String>,
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Set the factory up for this repository.
    ///
    /// Nothing is written inside it. The repository you are in, or the one
    /// at `--repository`: `--project` is ignored.
    Init {
        /// The repository to set up, by its absolute path on the server's
        /// machine, instead of the one you are in. For setting a project
        /// up from another machine.
        #[arg(long, value_name = "PATH")]
        repository: Option<PathBuf>,
    },
    /// List the projects the factory knows.
    ///
    /// List every project the factory is set up for. Works from any
    /// directory.
    Projects,
    /// Show the configuration in effect.
    ///
    /// The configuration of the repository you are in.
    Config,
    /// Capture a task in the backlog.
    Add {
        /// What is wanted, in your own words.
        description: String,
        /// Name for the task, its branch and its plan. Derived
        /// from the description when omitted.
        #[arg(long)]
        slug: Option<String>,
        /// Build it once its plan passes, without waiting for your
        /// approval of the plan.
        #[arg(long)]
        auto_build: bool,
        /// An image for the agents (PNG, JPEG, GIF, WebP). Repeat it.
        #[arg(long = "image", value_name = "PATH")]
        images: Vec<PathBuf>,
    },
    /// Rewrite a backlog task's description.
    ///
    /// Rewrite the description of a task in the backlog. Its title is made again.
    Edit { task: String, description: String },
    /// List the open tasks.
    ///
    /// List every task with its phase.
    List {
        /// Only the tasks whose next move is yours: in the backlog, with a
        /// plan to judge, or blocked.
        #[arg(long)]
        waiting: bool,
        /// Also the tasks closed or cancelled in the last 7 days.
        #[arg(long)]
        all: bool,
        /// The tasks closed or cancelled before the last 7 days, newest first, a
        /// page at a time.
        #[arg(long, conflicts_with_all = ["waiting", "all"])]
        archived: bool,
        /// With `--archived`: the order, newest (the default), cost (most
        /// expensive first) or longest (most agent time first).
        #[arg(long, requires = "archived")]
        sort: Option<String>,
        /// With `--archived`: how many tasks to skip.
        #[arg(long, requires = "archived")]
        offset: Option<u32>,
        /// With `--archived`: how many tasks to list, from 1 to 200 (50 by
        /// default).
        #[arg(long, requires = "archived")]
        limit: Option<u32>,
    },
    /// Show what is going on with a task.
    ///
    /// Show a task and the commands that are legal for it now.
    Status {
        /// The task's number or slug; picked with fzf when left out.
        task: Option<String>,
        /// Add the whole description, the paths, the playbook and every next
        /// step.
        #[arg(long)]
        full: bool,
        /// Add the usage and cost of each phase.
        #[arg(long)]
        cost: bool,
        /// Add both `--full` and `--cost`.
        #[arg(long)]
        all: bool,
    },
    /// Print a task's documents as Markdown.
    ///
    /// The documents are `request`, `proposal`, `design`, `specs`, `tasks`,
    /// `questions`, `findings` and `pr`. Left out, fzf picks one among those
    /// the task has. The text is plain Markdown, to pipe to `glow` or `less`.
    Show {
        /// The task's number or slug; picked with fzf when left out.
        task: Option<String>,
        /// The document: request, proposal, design, specs, tasks, questions,
        /// findings or pr.
        doc: Option<String>,
    },
    /// Follow what a task's agent is doing.
    ///
    /// Prints the last lines of the session at work, then what it does as it
    /// does it, and where the task is when the session ends. It starts and
    /// stops nothing: Ctrl-C only detaches.
    Attach {
        /// The task's number or slug; picked with fzf when left out.
        task: Option<String>,
    },
    /// Print what a phase's agent is told.
    ///
    /// Print what the agent of the task's current phase is told.
    #[command(hide = true)]
    Instructions { task: String },
    /// Show everything that happened to a task.
    ///
    /// Oldest first.
    History {
        task: Option<String>,
        /// Print absolute times instead of relative ones.
        #[arg(long)]
        absolute: bool,
    },
    /// Show what the factory did with a task.
    ///
    /// Show what happened to a task and what the factory did with it:
    /// runs that failed, agent sessions and gate rounds, oldest first.
    Log {
        task: Option<String>,
        /// Print absolute times instead of relative ones.
        #[arg(long)]
        absolute: bool,
    },
    /// Start planning a backlog task.
    ///
    /// Move a backlog task to planning: create its worktree and branch.
    Plan { task: Option<String> },
    /// Approve a plan and start building.
    ///
    /// Approve the plan of a task that is ready to build, which moves it to
    /// building.
    Build { task: Option<String> },
    /// Send a plan back to planning.
    ///
    /// Send the plan of a task back to planning with feedback.
    Feedback {
        task: String,
        text: String,
        /// An image for the agent that plans again (PNG, JPEG, GIF, WebP).
        /// Repeat it.
        #[arg(long = "image", value_name = "PATH")]
        images: Vec<PathBuf>,
    },
    /// Say how the phase ended (for agents).
    ///
    /// Say how the task's current phase ended. It is the last thing a
    /// phase's agent does: the factory checks the gate and moves the task
    /// afterwards.
    #[command(hide = true)]
    Report {
        task: String,
        /// done, plan-gap or needs-human.
        outcome: String,
        /// Why. Required for needs-human and plan-gap.
        #[arg(long)]
        reason: Option<String>,
        /// With done in publishing or revise: how hard the pull request is
        /// to judge, low, medium or high.
        #[arg(long)]
        complexity: Option<String>,
        /// Why the pull request has that complexity. Required with
        /// --complexity.
        #[arg(long = "complexity-reason")]
        complexity_reason: Option<String>,
        /// The change needs steps when it is deployed.
        #[arg(long = "deploy-steps")]
        deploy_steps: bool,
        /// Undoing the change needs a manual rollback.
        #[arg(long = "manual-rollback")]
        manual_rollback: bool,
    },
    /// Record what was done with a comment.
    ///
    /// Record what you did with a comment of the pull request, in a revise
    /// round: done, question, follow-up or finding.
    #[command(hide = true)]
    Comment {
        task: String,
        comment_id: String,
        outcome: String,
        /// One line on what was done.
        #[arg(long)]
        note: String,
        /// A reply the factory posts in the comment's thread.
        #[arg(long)]
        reply: Option<String>,
        /// The finding a `finding` outcome points at.
        #[arg(long)]
        finding: Option<String>,
        /// The question a `question` outcome points at.
        #[arg(long)]
        question: Option<String>,
    },
    /// Show a pull request's comments.
    ///
    /// The comments of a task's pull request, with their outcomes.
    Comments { task: Option<String> },
    /// Set a task's merge route.
    ///
    /// Set the merge route of a task: auto merges alone, human waits for a
    /// person's approval.
    Route {
        task: String,
        route: String,
        #[arg(long)]
        reason: Option<String>,
    },
    /// Approve a task's pull request.
    ///
    /// Approve the pull request of a task in review, with an `/approve`
    /// comment.
    Approve { task: Option<String> },
    /// Start a task's agent now.
    ///
    /// Ask the server to start a task's agent now, ahead of the tasks that
    /// wait for one and even if the scheduler is paused. The server drives
    /// the task for as long as the next move is an agent's; this prints
    /// the task and returns. Without a task, resumes the scheduler, which
    /// starts an agent for every task that waits on one: for every project,
    /// or with `--project` for that project only (it stays paused while
    /// every project is).
    Run {
        /// The task's number or slug.
        task: Option<String>,
        /// Stay and print what happens to the task, until its next move is
        /// not an agent's.
        #[arg(long, requires = "task")]
        follow: bool,
    },
    /// See and pause the scheduler.
    ///
    /// See and pause the server's scheduler, which starts an agent for
    /// every task that waits on one. With `--project`, for that project
    /// only.
    Scheduler {
        #[command(subcommand)]
        command: SchedulerCommands,
    },
    /// Check a phase's gate (for agents).
    ///
    /// Check the gate of the task's current phase without moving the task.
    #[command(hide = true)]
    Gate { task: String },
    /// Run a long, CPU-heavy command in a heavy-work slot (for agents).
    ///
    /// Runs `<program> [args…]` here, holding one slot of this machine's
    /// pool, which the gates share: it waits while every slot is held, and
    /// exits with the program's status. The pool's size is `heavy_slots` in
    /// `server.toml`. It never goes through a factory server.
    #[command(hide = true)]
    Heavy {
        task: String,
        /// The program and its arguments, after `--`.
        #[arg(last = true, required = true, value_name = "COMMAND")]
        command: Vec<String>,
    },
    /// Move a task on its outcome (for agents).
    ///
    /// Act on the reported outcome: check the gate and move the task.
    #[command(hide = true)]
    Advance { task: String },
    /// Answer a blocked task.
    ///
    /// Answer its questions, decide the findings that wait for your
    /// decision, or just comment, so it resumes in its phase. The
    /// task stays blocked while a question has no answer or a finding
    /// still waits for a decision; a comment alone is refused while
    /// questions wait for an answer.
    Answer {
        /// The task's number or slug; picked with fzf when left out.
        task: Option<String>,
        /// Answers to questions by id (`Q1=a`, `Q2="only on weekdays"`),
        /// decisions on findings by id (`F2=fix`, `F2=leave`, `F2=amend` when
        /// the code is right and the plan is corrected in place, or
        /// `F2=plan` when the scope changes and it is planned again), and
        /// anything else as a comment for the agent that resumes.
        answers: Vec<String>,
        /// An image for the agent that resumes (PNG, JPEG, GIF, WebP).
        /// Repeat it.
        #[arg(long = "image", value_name = "PATH")]
        images: Vec<PathBuf>,
    },
    /// See what a task asked.
    ///
    /// Ask a human something, and see what a task asked.
    Question {
        #[command(subcommand)]
        command: QuestionCommands,
    },
    /// See what verification found.
    ///
    /// Record and follow what verification found in a task.
    Finding {
        #[command(subcommand)]
        command: FindingCommands,
    },
    /// Close a task whose PR is merged.
    ///
    /// Close a task in review once its pull request is merged: remove its
    /// worktree and branch.
    Close { task: Option<String> },
    /// Cancel a task.
    ///
    /// Close its pull request and remove its worktree. The branch is kept.
    Cancel {
        task: Option<String>,
        /// Discard uncommitted files in the task's worktree.
        #[arg(long)]
        force: bool,
    },
    /// Delete a task's record.
    ///
    /// Delete the record of a backlog, closed or cancelled task.
    Remove { task: Option<String> },
    /// Start the factory server.
    ///
    /// On this machine: it serves the API every other command is a client
    /// of, and runs the agents. Runs until it is stopped, which stops the
    /// agents at work.
    Serve {
        /// An address to listen on. Repeat it for several, like the
        /// machine's tailnet address next to this machine's own.
        #[arg(long, value_name = "ADDRESS", default_value = factory_server::listen_addresses::DEFAULT_ADDRESS)]
        listen: Vec<SocketAddr>,
        /// Allow listening on every interface (`0.0.0.0`, `::`). The
        /// server has no accounts: whoever reaches it can use it.
        #[arg(long)]
        allow_all_interfaces: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum SchedulerCommands {
    /// Show the scheduler and what waits for it.
    ///
    /// Whether the scheduler is paused, the agents at work and the tasks
    /// that wait for one.
    Status,
    /// Stop starting agents.
    ///
    /// The ones at work finish their phase.
    Pause,
    /// Start agents again.
    Resume,
}

#[derive(Debug, Subcommand)]
pub enum FindingCommands {
    /// Record a finding. The factory gives it the task's next id.
    #[command(hide = true)]
    Add {
        task: String,
        #[command(flatten)]
        finding: FindingArgs,
    },
    /// Mark findings as fixed: the ones a human decided to fix or amend,
    /// and the plan-gap ones once the plan covers them.
    #[command(hide = true)]
    Fixed {
        task: String,
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// List a task's findings, the worst first.
    List {
        task: Option<String>,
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
    /// fix, leave, plan (the scope must change: plan again) or amend (the code
    /// is right: correct the plan in place). Required with needs-decision.
    #[arg(long)]
    pub recommendation: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum QuestionCommands {
    /// Ask a question. The factory gives it the task's next id. Report
    /// needs-human once every question is asked.
    #[command(hide = true)]
    Add {
        task: String,
        #[command(flatten)]
        question: QuestionArgs,
    },
    /// List what a task asked, with the answers.
    List {
        task: Option<String>,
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

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn it_should_hide_agent_verbs_from_the_top_level_help() {
        let mut command = Cli::command();
        let top = verbs(&command.render_help().to_string());
        let question = verbs(
            &command
                .find_subcommand_mut("question")
                .unwrap()
                .render_help()
                .to_string(),
        );
        let finding = verbs(
            &command
                .find_subcommand_mut("finding")
                .unwrap()
                .render_help()
                .to_string(),
        );

        assert_eq!(
            top,
            [
                "init",
                "projects",
                "config",
                "add",
                "edit",
                "list",
                "status",
                "show",
                "attach",
                "history",
                "log",
                "plan",
                "build",
                "feedback",
                "comments",
                "route",
                "approve",
                "run",
                "scheduler",
                "answer",
                "question",
                "finding",
                "close",
                "cancel",
                "remove",
                "serve",
                "help",
            ]
        );
        assert_eq!(question, ["list", "help"]);
        assert_eq!(finding, ["list", "help"]);
    }

    #[test]
    fn it_should_keep_every_verb_summary_short() {
        fn summaries(command: &clap::Command, path: &str) -> Vec<(String, String)> {
            command
                .get_subcommands()
                .filter(|sub| !sub.is_hide_set() && sub.get_name() != "help")
                .flat_map(|sub| {
                    let name = format!("{path} {}", sub.get_name());
                    let about = sub.get_about().map(|about| about.to_string());
                    [(name.clone(), about.unwrap_or_default())]
                        .into_iter()
                        .chain(summaries(sub, &name))
                        .collect::<Vec<_>>()
                })
                .collect()
        }

        let long: Vec<(String, String)> = summaries(&Cli::command(), "factory")
            .into_iter()
            .filter(|(_, about)| {
                about.is_empty() || about.chars().count() > 45 || about.contains('\n')
            })
            .collect();

        assert_eq!(long, vec![]);
    }

    #[test]
    fn it_should_not_repeat_a_verb_summary_in_its_long_help() {
        fn repeated(command: &clap::Command, path: &str) -> Vec<String> {
            command
                .get_subcommands()
                .flat_map(|sub| {
                    let name = format!("{path} {}", sub.get_name());
                    let summary = sub.get_about().map(|about| about.to_string());
                    let long = sub.get_long_about().map(|about| about.to_string());
                    let rest = long.as_deref().and_then(|long| long.split_once("\n\n"));
                    let own = match (summary, rest) {
                        (Some(summary), Some((_, rest))) if rest.starts_with(&summary) => {
                            vec![name.clone()]
                        }
                        _ => vec![],
                    };
                    own.into_iter()
                        .chain(repeated(sub, &name))
                        .collect::<Vec<_>>()
                })
                .collect()
        }

        assert_eq!(repeated(&Cli::command(), "factory"), Vec::<String>::new());
    }

    #[test]
    fn it_should_offer_amend_as_a_recommendation_of_a_finding() {
        let mut command = Cli::command();
        let add = command
            .find_subcommand_mut("finding")
            .unwrap()
            .find_subcommand_mut("add")
            .unwrap();
        let help = add
            .get_arguments()
            .find(|arg| arg.get_id() == "recommendation")
            .and_then(|arg| arg.get_help())
            .map(ToString::to_string);

        assert_eq!(
            help,
            Some(
                "fix, leave, plan (the scope must change: plan again) or amend (the code \
                 is right: correct the plan in place). Required with needs-decision"
                    .to_string()
            )
        );
    }

    fn verbs(help: &str) -> Vec<String> {
        help.lines()
            .skip_while(|line| !line.starts_with("Commands:"))
            .skip(1)
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.split_whitespace().next().map(String::from))
            .collect()
    }
}
