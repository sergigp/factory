use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use factory_core::api::Api;
use factory_core::api::command::Command;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::api::query::Query;
use factory_core::api::reply::Reply;
use factory_core::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use factory_core::views::task_view::{TaskListView, TaskView};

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
        let reply = if titled_again {
            self.titling_soon(&project, reply)
        } else {
            reply
        };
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

    /// Numbers the tasks of every project that were stored without a number.
    /// Failures are said on the error stream. Blocks until done.
    pub fn number_tasks(&self) {
        let everywhere = ProjectSelector::directory(PathBuf::new());
        let Ok(Reply::Board(board)) = self.query(&everywhere, Query::ListAll { waiting: false })
        else {
            return;
        };
        for project in board.projects {
            let selector = everywhere.clone().named(project.name.clone());
            if let Err(error) = self.execute(&selector, Command::NumberTasks) {
                eprintln!(
                    "factory server: could not number the tasks of {}: {}",
                    project.name, error.message
                );
            }
        }
    }

    /// Backfills the usage of every project's tasks stored without one.
    /// Failures are said on the error stream. Blocks until done.
    pub fn backfill_usage(&self) {
        let everywhere = ProjectSelector::directory(PathBuf::new());
        let Ok(Reply::Board(board)) = self.query(&everywhere, Query::ListAll { waiting: false })
        else {
            return;
        };
        for project in board.projects {
            let selector = everywhere.clone().named(project.name.clone());
            if let Err(error) = self.execute(&selector, Command::BackfillUsage) {
                eprintln!(
                    "factory server: could not backfill the usage of {}: {}",
                    project.name, error.message
                );
            }
        }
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
        match reply {
            Reply::Task(task) => Reply::Task(self.task_with_title_pending(project, task)),
            Reply::Tasks(list) => Reply::Tasks(TaskListView {
                tasks: (list.tasks.into_iter())
                    .map(|task| self.task_with_title_pending(project, task))
                    .collect(),
                ..list
            }),
            Reply::Board(board) => Reply::Board(ProjectBoardListView {
                projects: (board.projects.into_iter())
                    .map(|board| self.board_with_title_pending(board))
                    .collect(),
                ..board
            }),
            other => other,
        }
    }

    /// The reply of a command after which the task is titled: its task, if
    /// it has no title, marked as being titled, so no client sees it
    /// without saying so.
    fn titling_soon(&self, project: &ProjectSelector, reply: Reply) -> Reply {
        match reply {
            Reply::Task(view) if view.title.is_none() => {
                self.mark_titling(project, &view.slug);
                Reply::Task(TaskView {
                    title_pending: true,
                    ..view
                })
            }
            other => other,
        }
    }

    fn mark_titling(&self, project: &ProjectSelector, task: &str) {
        if let Some(key) = self.key(project, task) {
            self.titling().insert(key);
        }
    }

    fn unmark_titling(&self, project: &ProjectSelector, task: &str) {
        if let Some(key) = self.key(project, task) {
            self.titling().remove(&key);
        }
    }

    fn key(&self, project: &ProjectSelector, task: &str) -> Option<TaskKey> {
        let project = self.api.project_name(project).ok()?;
        Some(TaskKey {
            project,
            task: task.to_string(),
        })
    }

    fn titling(&self) -> MutexGuard<'_, HashSet<TaskKey>> {
        self.titling.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// The task, pending a title while it has none and the title agent is
    /// making it.
    fn task_with_title_pending(&self, project: &str, task: TaskView) -> TaskView {
        let key = TaskKey {
            project: project.to_string(),
            task: task.slug.clone(),
        };
        let title_pending = task.title.is_none() && self.titling().contains(&key);
        TaskView {
            title_pending,
            ..task
        }
    }

    fn board_with_title_pending(&self, board: ProjectBoardView) -> ProjectBoardView {
        ProjectBoardView {
            tasks: (board.tasks.into_iter())
                .map(|task| self.task_with_title_pending(&board.name, task))
                .collect(),
            ..board
        }
    }

    fn title_soon(&self, project: &ProjectSelector, reply: &Reply) {
        let Reply::Task(view) = reply else {
            return;
        };
        let (factory, project, task) = (self.clone(), project.clone(), view.slug.clone());
        thread::spawn(move || factory.title(&project, task));
    }

    /// Executes `Title`, the task pending its title meanwhile; a failure
    /// goes to the error stream as "factory server: no title for
    /// <project>/<task>: <message>", and `changed` is published for the
    /// task, so clients see it is no longer pending.
    fn title(&self, project: &ProjectSelector, task: String) {
        self.mark_titling(project, &task);
        let command = Command::Title { task: task.clone() };
        let titled = self.execute(project, command);
        self.unmark_titling(project, &task);
        if let Err(error) = titled {
            self.say_no_title(project, task, &error);
        }
    }

    fn say_no_title(&self, project: &ProjectSelector, task: String, error: &ApiError) {
        let name = self.api.project_name(project);
        let shown = name
            .as_ref()
            .map_or_else(|_| project.directory.display().to_string(), String::clone);
        eprintln!(
            "factory server: no title for {shown}/{task}: {}",
            error.message
        );
        if let Ok(project) = name {
            self.events.publish(Event {
                project,
                task: Some(task),
                kind: EventKind::Changed,
            });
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use factory_core::domain::task::phase_usage::PhaseUsage;
    use factory_core::domain::task::task::Task;
    use factory_core::domain::task::task_usage::TaskUsage;
    use factory_core::infrastructure::repositories::file_task_repository::{
        FileTaskRepository, TaskRepository,
    };
    use factory_core::infrastructure::shared::factory_paths::FactoryPaths;
    use factory_core::test_support::{clock, initialise_project, some_task};
    use factory_core::wiring::{Ports, TestWiring};

    use super::*;

    const PROJECTS: [&str; 2] = ["todo-cli", "web"];

    #[test]
    fn it_should_backfill_the_usage_of_every_project() {
        let home = tempfile::tempdir().unwrap();
        for name in PROJECTS {
            stored_without_usage(home.path(), name);
        }
        let api = Api::over(Arc::new(TestWiring::new(
            home.path(),
            home.path().join("no-repository"),
            Ports::fake(clock(), home.path().join("playbooks")),
        )));

        Factory::new(api, EventBus::new()).backfill_usage();

        let expected = Some(TaskUsage {
            planning: PhaseUsage {
                cost_micros: 1_500_000,
                seconds: 0,
            },
            ..TaskUsage::default()
        });
        assert_eq!(
            PROJECTS.map(|name| tasks_of(home.path(), name).list().unwrap()[0].usage),
            [expected, expected]
        );
    }

    fn stored_without_usage(home: &Path, project: &str) {
        initialise_project(home, project, &format!("/code/{project}"));
        let task = Task {
            usage: None,
            ..some_task()
        };
        tasks_of(home, project).save(&task).unwrap();
        let logs = FactoryPaths::at("/code", home.join(project)).agent_logs_dir(&task.slug);
        fs::create_dir_all(&logs).unwrap();
        fs::write(
            logs.join("20260101T000000Z-planning.jsonl"),
            "{\"type\":\"result\",\"total_cost_usd\":1.5,\"usage\":{\"output_tokens\":1,\"cache_creation_input_tokens\":1}}\n",
        )
        .unwrap();
    }

    fn tasks_of(home: &Path, project: &str) -> FileTaskRepository {
        FileTaskRepository::new(FactoryPaths::at("/code", home.join(project)))
    }
}
