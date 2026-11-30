use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::project::project::Project;

pub trait ProjectRepository: Send + Sync {
    /// Every project, ordered by name.
    fn list(&self) -> anyhow::Result<Vec<Project>>;
}

/// Finds the projects as the folders of the factory's home that hold a
/// configuration naming their repository.
pub struct FileProjectRepository {
    home: PathBuf,
}

impl FileProjectRepository {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }
}

impl ProjectRepository for FileProjectRepository {
    fn list(&self) -> anyhow::Result<Vec<Project>> {
        if !self.home.exists() {
            return Ok(vec![]);
        }
        let entries = fs::read_dir(&self.home)
            .with_context(|| format!("could not read {}", self.home.display()))?;
        let mut projects: Vec<Project> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| project_in(&entry.path()))
            .collect();
        projects.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(projects)
    }
}

/// A folder without a readable configuration, or whose configuration names
/// no repository, is not a project.
fn project_in(dir: &Path) -> Option<Project> {
    let content = fs::read_to_string(dir.join("config.toml")).ok()?;
    let config: FactoryConfig = toml::from_str(&content).ok()?;
    Some(Project {
        name: dir.file_name()?.to_str()?.to_string(),
        repository: PathBuf::from(config.repository?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_list_the_projects_ordered_by_name() {
        let home = tempfile::tempdir().unwrap();
        initialise(home.path(), "todo-cli", "/code/todo-cli");
        initialise(home.path(), "api", "/code/work/api");
        let repository = FileProjectRepository::new(home.path());

        assert_eq!(
            repository.list().unwrap(),
            vec![
                Project {
                    name: "api".to_string(),
                    repository: PathBuf::from("/code/work/api"),
                },
                Project {
                    name: "todo-cli".to_string(),
                    repository: PathBuf::from("/code/todo-cli"),
                },
            ]
        );
    }

    #[test]
    fn it_should_skip_folders_that_are_not_projects() {
        let home = tempfile::tempdir().unwrap();
        initialise(home.path(), "todo-cli", "/code/todo-cli");
        fs::create_dir_all(home.path().join("worktrees")).unwrap();
        fs::create_dir_all(home.path().join("broken")).unwrap();
        fs::write(home.path().join("broken/config.toml"), "not toml =").unwrap();
        fs::create_dir_all(home.path().join("anonymous")).unwrap();
        fs::write(
            home.path().join("anonymous/config.toml"),
            "base_branch = \"main\"\n",
        )
        .unwrap();
        let repository = FileProjectRepository::new(home.path());

        assert_eq!(
            repository.list().unwrap(),
            vec![Project {
                name: "todo-cli".to_string(),
                repository: PathBuf::from("/code/todo-cli"),
            }]
        );
    }

    #[test]
    fn it_should_list_nothing_if_the_factory_home_does_not_exist() {
        let home = tempfile::tempdir().unwrap();
        let repository = FileProjectRepository::new(home.path().join("missing"));

        assert_eq!(repository.list().unwrap(), vec![]);
    }

    fn initialise(home: &Path, name: &str, repository: &str) {
        fs::create_dir_all(home.join(name)).unwrap();
        fs::write(
            home.join(name).join("config.toml"),
            format!("repository = \"{repository}\"\nbase_branch = \"main\"\n"),
        )
        .unwrap();
    }
}
