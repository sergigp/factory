use std::fmt;

use serde::{Deserialize, Serialize};

use super::readiness_view::ReadinessView;
use super::task_view::{TaskListView, TaskView};
use crate::domain::project::project::Project;
use crate::domain::task::errors::TaskError;
use crate::domain::task::task_summary::TaskSummary;

/// A project with its tasks, as a board shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectBoardView {
    pub name: String,
    pub repository: String,
    pub readiness: ReadinessView,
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
    pub fn new(
        project: Project,
        readiness: ReadinessView,
        tasks: Result<Vec<TaskSummary>, TaskError>,
    ) -> Self {
        let (tasks, error) = match tasks {
            Ok(tasks) => (tasks.into_iter().map(TaskView::from).collect(), None),
            Err(error) => (vec![], Some(format!("{:#}", anyhow::Error::from(error)))),
        };
        Self {
            name: project.name,
            repository: project.repository.display().to_string(),
            readiness,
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
                if !project.readiness.ready {
                    writeln!(f, "not ready: {}", project.readiness.missing.join("; "))?;
                }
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::task::phase::Phase;
    use crate::test_support::{ready, task_in};

    #[test]
    fn it_should_show_every_project_with_its_tasks() {
        let view = ProjectBoardListView {
            projects: vec![
                ProjectBoardView::new(
                    project("todo-cli"),
                    ready(),
                    Ok(vec![summary(Phase::Building), summary(Phase::Backlog)]),
                ),
                ProjectBoardView::new(project("api"), ready(), Ok(vec![])),
            ],
            waiting_only: false,
        };

        assert_eq!(
            view.to_string(),
            "todo-cli  (/home/me/todo-cli)\n\
             add-due-dates                    building               \n\
             add-due-dates                    backlog                \n\
             \n\
             api  (/home/me/api)\n\
             no tasks; add one with `factory add \"<description>\"`\n"
        );
    }

    #[test]
    fn it_should_show_why_the_tasks_of_a_project_could_not_be_read() {
        let view = ProjectBoardListView {
            projects: vec![
                ProjectBoardView::new(
                    project("todo-cli"),
                    ready(),
                    Err(TaskError::Infrastructure(
                        anyhow::anyhow!("Permission denied").context("could not read tasks"),
                    )),
                ),
                ProjectBoardView::new(project("api"), ready(), Ok(vec![])),
            ],
            waiting_only: true,
        };

        assert_eq!(
            view.to_string(),
            "todo-cli  (/home/me/todo-cli)\n\
             could not read the tasks: could not read tasks: Permission denied\n\
             \n\
             api  (/home/me/api)\n\
             no task is waiting on you\n"
        );
    }

    #[test]
    fn it_should_say_how_to_set_up_a_project_if_there_is_none() {
        let views = [false, true].map(|waiting_only| {
            ProjectBoardListView {
                projects: vec![],
                waiting_only,
            }
            .to_string()
        });

        assert_eq!(
            views,
            [
                "no projects; run `factory init` inside a repository\n",
                "no projects; run `factory init` inside a repository\n"
            ]
            .map(String::from)
        );
    }

    fn project(name: &str) -> Project {
        Project {
            name: name.to_string(),
            repository: PathBuf::from("/home/me").join(name),
        }
    }

    fn summary(phase: Phase) -> TaskSummary {
        TaskSummary {
            task: task_in(phase),
            agent_running: false,
            agent_started_at: None,
            open_questions: 0,
            findings_awaiting_decision: 0,
            plan_progress: None,
            archived: false,
            attachments: Vec::new(),
        }
    }
}
