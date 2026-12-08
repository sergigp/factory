use std::path::PathBuf;

use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::Coded;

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

impl Coded for ProjectError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotFound(_) => ErrorCode::ProjectNotFound,
            Self::NotInRepository(_) => ErrorCode::NotInRepository,
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn it_should_give_every_project_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            ProjectError::NotFound("api".to_string()),
            ProjectError::NotInRepository(PathBuf::from("/tmp")),
            ProjectError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::ProjectNotFound,
                ErrorCode::NotInRepository,
                ErrorCode::Internal
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }
}
