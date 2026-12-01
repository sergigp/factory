use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::project::project::Project;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectView {
    pub name: String,
    pub repository: String,
}

/// Every project the factory is set up for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProjectListView(pub Vec<ProjectView>);

impl From<Project> for ProjectView {
    fn from(project: Project) -> Self {
        Self {
            name: project.name,
            repository: project.repository.display().to_string(),
        }
    }
}

impl From<Vec<Project>> for ProjectListView {
    fn from(projects: Vec<Project>) -> Self {
        Self(projects.into_iter().map(ProjectView::from).collect())
    }
}

impl fmt::Display for ProjectListView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return writeln!(f, "no projects; run `factory init` inside a repository");
        }
        let width = self
            .0
            .iter()
            .map(|project| project.name.len())
            .max()
            .unwrap_or(0);
        self.0
            .iter()
            .try_for_each(|project| writeln!(f, "{:<width$}  {}", project.name, project.repository))
    }
}
