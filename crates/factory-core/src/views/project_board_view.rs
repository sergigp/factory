use std::fmt;

use serde::{Deserialize, Serialize};

use super::task_view::{TaskListView, TaskView};
use crate::domain::project::project::Project;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_summary::TaskSummary;

/// A project with its tasks, as a board shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectBoardView {
    pub name: String,
    pub repository: String,
    pub tasks: Vec<TaskView>,
    /// Set when this project's tasks could not be read; the other projects
    /// are still shown.
    pub error: Option<String>,
}

/// Every project with its tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProjectBoardListView {
    pub projects: Vec<ProjectBoardView>,
    /// Whether only the tasks waiting on a human were asked for, which
    /// changes what an empty list means.
    #[serde(skip)]
    pub waiting_only: bool,
}

impl ProjectBoardView {
    /// A project whose tasks could not be read is still shown, with why.
    pub fn new(project: Project, tasks: Result<Vec<TaskSummary>, TaskError>) -> Self {
        let (tasks, error) = match tasks {
            Ok(tasks) => (tasks.into_iter().map(TaskView::from).collect(), None),
            Err(error) => (vec![], Some(format!("{:#}", anyhow::Error::from(error)))),
        };
        Self {
            name: project.name,
            repository: project.repository.display().to_string(),
            tasks,
            error,
        }
    }
}

impl fmt::Display for ProjectBoardListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.projects.is_empty() {
            return writeln!(f, "no projects; run `factory init` inside a repository");
        }
        self.projects
            .iter()
            .enumerate()
            .try_for_each(|(index, project)| {
                if index > 0 {
                    writeln!(f)?;
                }
                writeln!(f, "{}  ({})", project.name, project.repository)?;
                match &project.error {
                    Some(error) => writeln!(f, "could not read the tasks: {error}"),
                    None => write!(
                        f,
                        "{}",
                        TaskListView {
                            tasks: project.tasks.clone(),
                            waiting_only: self.waiting_only,
                        }
                    ),
                }
            })
    }
}
