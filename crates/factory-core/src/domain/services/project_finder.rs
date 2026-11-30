use std::sync::Arc;

use crate::domain::project::project::Project;
use crate::domain::task::errors::TaskError;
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
    fn list(&self) -> Result<Vec<Project>, TaskError>;
}

impl ProjectFinderApi for ProjectFinder {
    fn list(&self) -> Result<Vec<Project>, TaskError> {
        Ok(self.projects.list()?)
    }
}
