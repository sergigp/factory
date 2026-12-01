use std::path::PathBuf;

use crate::domain::shared::errors::{ErrorCode, INTERNAL};

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error(
        "project '{0}' not found; `factory projects` lists the projects the factory is set up for"
    )]
    NotFound(String),
    #[error(
        "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
        .0.display()
    )]
    NotInRepository(PathBuf),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl ErrorCode for ProjectError {
    fn code(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "project-not-found",
            Self::NotInRepository(_) => "not-in-repository",
            Self::Infrastructure(_) => INTERNAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn it_should_give_every_project_error_its_own_code() {
        let codes: Vec<&str> = [
            ProjectError::NotFound("api".to_string()),
            ProjectError::NotInRepository(PathBuf::from("/tmp")),
            ProjectError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(ErrorCode::code)
        .collect();

        assert_eq!(
            codes,
            vec!["project-not-found", "not-in-repository", "internal"]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }
}
