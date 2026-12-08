//! The one way into the factory: every verb is a `Command` (it changes
//! state) or a `Query` (it reads), sent with the project it is about.
//! Inputs are plain data, outputs are the views, and every failure is an
//! `ApiError` with its stable code. The command line calls it in-process; a
//! server can put the same calls behind HTTP.

pub mod command;
mod commands;
pub mod error;
pub(crate) mod error_message;
pub mod project_selector;
mod queries;
pub mod query;
pub mod reply;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use command::Command;
use error::ApiError;
use error_message::task_error_message;
use project_selector::ProjectSelector;
use query::Query;
use reply::Reply;

use crate::domain::project::errors::ProjectError;
use crate::domain::project::project::Project;
use crate::domain::services::project_finder::{ProjectFinder, ProjectFinderApi};
use crate::domain::services::readiness_checker::ReadinessCheckerApi;
use crate::domain::task::errors::TaskError;
use crate::infrastructure::shared::agent_supervisor::AgentSupervisor;
use crate::views::readiness_view::ReadinessView;
use crate::wiring::{self, MachineWiring, Services, SupervisedWiring, Wiring};

#[derive(Clone)]
pub struct Api {
    wiring: Arc<dyn Wiring>,
}

impl Api {
    /// The factory of this machine.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::over(Arc::new(MachineWiring::default()))
    }

    /// The factory built on the wiring given.
    pub fn over(wiring: Arc<dyn Wiring>) -> Self {
        Self { wiring }
    }

    /// The same factory, its agents driven by `supervisor`: a cancel halts
    /// the agent at work on its task, and a log follower finds the session
    /// at work.
    pub fn supervised_by(self, supervisor: Arc<dyn AgentSupervisor>) -> Self {
        Self::over(Arc::new(SupervisedWiring::new(self.wiring, supervisor)))
    }

    /// Changes the factory's state. `init` always sets up the repository of
    /// the selector's directory; every other command acts on the project
    /// selected.
    pub fn execute(&self, project: &ProjectSelector, command: Command) -> Result<Reply, ApiError> {
        let services = match command {
            Command::Init => self.open_repository(project)?,
            _ => self.open(project)?,
        };
        commands::execute(&services, command)
    }

    /// Reads the factory's state. The queries about every project need no
    /// project; every other query is about the project selected.
    pub fn query(&self, project: &ProjectSelector, query: Query) -> Result<Reply, ApiError> {
        match query {
            Query::Projects => {
                Ok(
                    queries::projects(&self.projects(), |project| self.readiness_of(project))?
                        .into(),
                )
            }
            Query::ListAll { waiting } => Ok(queries::list_all(
                &self.projects(),
                |project| {
                    let paths = wiring::project_paths_in(&self.wiring.home(), project);
                    let clock = self.wiring.ports(&paths).clock;
                    wiring::task_lister(paths, clock)
                },
                |project| self.readiness_of(project),
                project.project.as_deref(),
                waiting,
            )?
            .into()),
            query => queries::answer(&self.open(project)?, query),
        }
    }

    /// Where the factory keeps every project's files.
    pub fn home(&self) -> PathBuf {
        self.wiring.home()
    }

    /// Opens the services of the project selected: the one named, or else
    /// the repository that contains the selector's directory. For what is
    /// not a command or a query yet.
    pub fn open(&self, project: &ProjectSelector) -> Result<Services, ApiError> {
        match &project.project {
            Some(name) => {
                let project = self.projects().find(name)?;
                Ok(Services::open_project(self.wiring.as_ref(), &project)?)
            }
            None => self.open_repository(project),
        }
    }

    /// The name of the project selected: the one named, or else the one of
    /// the repository that contains the selector's directory.
    pub fn project_name(&self, project: &ProjectSelector) -> Result<String, ApiError> {
        match &project.project {
            Some(name) => Ok(name.clone()),
            None => Ok(wiring::project_name(&self.open_repository(project)?.paths)),
        }
    }

    /// Opens the services of the repository that contains the selector's
    /// directory, whatever project it names.
    fn open_repository(&self, project: &ProjectSelector) -> Result<Services, ApiError> {
        let directory = &project.directory;
        self.wiring
            .repository_root(directory)
            .map_err(|_| ProjectError::NotInRepository(directory.clone()))?;
        Ok(Services::open(self.wiring.as_ref(), directory)?)
    }

    /// The project's readiness, checked now. A project whose services
    /// cannot be opened, or whose readiness cannot be checked, is not
    /// ready, with why.
    fn readiness_of(&self, project: &Project) -> ReadinessView {
        Services::open_project(self.wiring.as_ref(), project)
            .map_err(TaskError::from)
            .and_then(|services| services.readiness.check())
            .map_or_else(
                |error| ReadinessView::unknown(&task_error_message(&error)),
                ReadinessView::from,
            )
    }

    fn projects(&self) -> ProjectFinder {
        wiring::project_finder_in(&self.wiring.home())
    }
}
