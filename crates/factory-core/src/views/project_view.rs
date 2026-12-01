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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_list_the_projects_with_their_repositories() {
        let view = ProjectListView(vec![
            project("todo-cli", "/home/me/todo-cli"),
            project("api", "/home/me/work/api"),
        ]);

        assert_eq!(
            view.to_string(),
            "todo-cli  /home/me/todo-cli\n\
             api       /home/me/work/api\n"
        );
    }

    #[test]
    fn it_should_say_how_to_set_up_a_project_if_there_is_none() {
        assert_eq!(
            ProjectListView(vec![]).to_string(),
            "no projects; run `factory init` inside a repository\n"
        );
    }

    fn project(name: &str, repository: &str) -> ProjectView {
        ProjectView {
            name: name.to_string(),
            repository: repository.to_string(),
        }
    }
}
