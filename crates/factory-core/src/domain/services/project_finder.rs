use std::sync::Arc;

use crate::domain::project::errors::ProjectError;
use crate::domain::project::project::Project;
use crate::infrastructure::repositories::file_project_repository::ProjectRepository;

pub struct ProjectFinder {
    projects: Arc<dyn ProjectRepository>,
}

impl ProjectFinder {
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }
}

pub trait ProjectFinderApi: Send + Sync {
    /// Every repository the factory is set up for, ordered by name.
    fn list(&self) -> Result<Vec<Project>, ProjectError>;
    /// The project with that name. Fails if the factory is not set up for
    /// it.
    fn find(&self, name: &str) -> Result<Project, ProjectError>;
}

impl ProjectFinderApi for ProjectFinder {
    fn list(&self) -> Result<Vec<Project>, ProjectError> {
        Ok(self.projects.list()?)
    }

    fn find(&self, name: &str) -> Result<Project, ProjectError> {
        self.list()?
            .into_iter()
            .find(|project| project.name == name)
            .ok_or_else(|| ProjectError::NotFound(name.to_string()))
    }
}
