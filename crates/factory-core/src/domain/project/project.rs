use std::path::{Path, PathBuf};

use anyhow::bail;

/// The one library of playbooks, shared by every project, in the factory's
/// home. No project may take its name.
pub const PLAYBOOKS_DIR: &str = "playbooks";

/// A repository the factory is set up for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The repository's directory name, which also names the project's home.
    pub name: String,
    /// The repository's main checkout.
    pub repository: PathBuf,
}

impl Project {
    /// Fails if `home` cannot be a project's home: a project's home is named
    /// after its repository's directory, so one named `playbooks` would be
    /// the shared playbooks folder.
    pub fn ensure_home(home: &Path) -> anyhow::Result<()> {
        if home.file_name().is_some_and(|name| name == PLAYBOOKS_DIR) {
            bail!(
                "a repository named `{PLAYBOOKS_DIR}` cannot be a project: {} holds the shared \
                 playbooks; rename the repository's directory",
                home.display()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_accept_the_home_of_a_repository() {
        assert_eq!(
            Project::ensure_home(Path::new("/home/me/.factory/todo-cli"))
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_fail_if_the_home_is_the_shared_playbooks_folder() {
        assert_eq!(
            Project::ensure_home(Path::new("/home/me/.factory/playbooks"))
                .map_err(|error| error.to_string()),
            Err(
                "a repository named `playbooks` cannot be a project: /home/me/.factory/playbooks \
                 holds the shared playbooks; rename the repository's directory"
                    .to_string()
            )
        );
    }
}
