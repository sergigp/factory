use serde::Serialize;

use crate::domain::project::project::Project;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectView {
    pub name: String,
    pub repository: String,
}

impl From<Project> for ProjectView {
    fn from(project: Project) -> Self {
        Self {
            name: project.name,
            repository: project.repository.display().to_string(),
        }
    }
}
