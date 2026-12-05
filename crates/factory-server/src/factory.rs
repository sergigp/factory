use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::task_view::TaskView;

use crate::events::{Event, EventBus, EventKind};
use crate::scheduler::TaskKey;

const HUMAN: &str = "human";
/// The phases of a task the factory is done with.
const TERMINAL_PHASES: [&str; 2] = ["closed", "cancelled"];

/// The factory as the server runs it: the core's API, telling every
/// listener what each command changed.
#[derive(Clone)]
pub struct Factory {
    api: Api,
    events: EventBus,
    /// The tasks whose title the title agent is making now.
    titling: Arc<Mutex<HashSet<TaskKey>>>,
}

impl Factory {
    pub fn new(api: Api, events: EventBus) -> Self {
        Self {
            api,
            events,
            titling: Arc::default(),
        }
    }

    /// Where the factory says what changed.
    pub fn events(&self) -> EventBus {
        self.events.clone()
    }

    /// Runs a command and, when it succeeds, publishes `changed` for its
    /// task, then `waits-on-human` if the task's next move became a
    /// human's. A task that is created waiting on a human did not become
    /// so: only `changed` is published for it. The wait is said once: a
    /// run that then finds the task waiting does not say it again. After an
    /// `Add` or an `Edit` that succeeds it also titles the task on a thread
    /// of its own.
    pub fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, ApiError> {
        let project = match command {
            Command::Init => ProjectSelector::directory(&project.directory),
            _ => project.clone(),
        };
        let titled_again = matches!(command, Command::Add { .. } | Command::Edit { .. });
        let named = command.task().map(String::from);
        let waited_on = named
            .as_deref()
            .and_then(|task| self.waits_on(&project, task));
        let reply = self.api.execute(&project, command)?;
        self.announce(&project, named, waited_on, &reply);
        if titled_again {
            self.title_soon(&project, &reply);
        }
        Ok(reply)
    }

    /// Titles, one at a time, every task of every project that has no title
    /// and is neither closed nor cancelled. Blocks until done.
    pub fn title_untitled(&self) {
        let everywhere = ProjectSelector::directory(PathBuf::new());
        let Ok(Reply::Board(board)) = self.query(&everywhere, Query::ListAll { waiting: false })
        else {
            return;
        };
        board
            .projects
            .into_iter()
            .flat_map(|project| {
                let selector = everywhere.clone().named(project.name);
                project
                    .tasks
                    .into_iter()
                    .filter(is_untitled_and_open)
                    .map(move |task| (selector.clone(), task.slug))
            })
            .for_each(|(project, task)| self.title(&project, task));
    }

    pub fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, ApiError> {
        self.api.query(project, query)
    }

    /// The name of the project a request is about, as events carry it.
    pub fn project_name(&self, project: &ProjectSelector) -> Result<String, ApiError> {
        self.api.project_name(project)
    }

    /// The task views of a task, project tasks or board reply, each with
    /// `title_pending` set while its title is being made. `project` names
    /// the project of the first two.
    pub fn with_title_pending(&self, project: &str, reply: Reply) -> Reply {
        reply
    }

    fn mark_titling(&self, project: &ProjectSelector, task: &str) {}

    fn unmark_titling(&self, project: &ProjectSelector, task: &str) {}

    fn title_soon(&self, project: &ProjectSelector, reply: &Reply) {
        let Reply::Task(view) = reply else {
            return;
        };
        let (factory, project, task) = (self.clone(), project.clone(), view.slug.clone());
        thread::spawn(move || factory.title(&project, task));
    }

    /// Executes `Title`; a failure goes to the error stream as
    /// "factory server: no title for <project>/<task>: <message>".
    fn title(&self, project: &ProjectSelector, task: String) {
        let command = Command::Title { task: task.clone() };
        if let Err(error) = self.execute(project, command) {
            let name = self
                .api
                .project_name(project)
                .unwrap_or_else(|_| project.directory.display().to_string());
            eprintln!(
                "factory server: no title for {name}/{task}: {}",
                error.message
            );
        }
    }

    fn announce(
        &self,
        project: &ProjectSelector,
        named: Option<String>,
        waited_on: Option<String>,
        reply: &Reply,
    ) {
        let Ok(project) = self.api.project_name(project) else {
            return;
        };
        let (shown, waits_on) = shown_task(reply);
        let waited_on_other = waited_on.is_some_and(|before| before != HUMAN);
        let task = named.or(shown);
        self.events.publish(Event {
            project: project.clone(),
            task: task.clone(),
            kind: EventKind::Changed,
        });
        let Some(task) = task else {
            return;
        };
        if waited_on_other || waits_on.is_some_and(|now| now != HUMAN) {
            self.events.wait_on_human_ended(&project, &task);
        }
        if waited_on_other && waits_on == Some(HUMAN) {
            self.events.publish_wait_on_human(&project, &task);
        }
    }

    /// Whose move the task's next one is, if the task can be read.
    fn waits_on(&self, project: &ProjectSelector, task: &str) -> Option<String> {
        let status = Query::Status {
            task: task.to_string(),
        };
        match self.api.query(project, status) {
            Ok(Reply::Task(view)) => Some(view.waits_on),
            _ => None,
        }
    }
}

/// Whether the task still needs a title: it has none and is neither closed
/// nor cancelled.
fn is_untitled_and_open(task: &TaskView) -> bool {
    task.title.is_none() && !TERMINAL_PHASES.contains(&task.phase.as_str())
}

/// The task a reply shows and whose move its next one is, for the replies
/// that say so.
fn shown_task(reply: &Reply) -> (Option<String>, Option<&str>) {
    match reply {
        Reply::Task(view) => (Some(view.slug.clone()), Some(&view.waits_on)),
        Reply::Advance(view) => (Some(view.slug.clone()), Some(&view.waits_on)),
        _ => (None, None),
    }
}
