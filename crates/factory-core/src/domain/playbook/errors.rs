use super::playbook_name::PlaybookName;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::shared::errors::{Coded, ValidationError};
use crate::domain::task::phase::Phase;

#[derive(Debug, thiserror::Error)]
pub enum PlaybookError {
    #[error("no playbook declared for {0}; set `playbook` under [{0}] in the config")]
    NotDeclared(Phase),
    #[error(
        "playbook '{0}' not found; create {0}.md in the playbooks directory \
         (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
    )]
    NotFound(PlaybookName),
    #[error(
        "playbook '{name}' is written for {written_for}, but it is declared for {declared_for}"
    )]
    WrongPhase {
        name: PlaybookName,
        written_for: Phase,
        declared_for: Phase,
    },
    #[error("the factory is not initialised in this repository; run `factory init`")]
    NotInitialised,
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Infrastructure(#[from] anyhow::Error),
}

impl Coded for PlaybookError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::NotDeclared(_) => ErrorCode::PlaybookNotDeclared,
            Self::NotFound(_) => ErrorCode::PlaybookNotFound,
            Self::WrongPhase { .. } => ErrorCode::PlaybookWrongPhase,
            Self::NotInitialised => ErrorCode::NotInitialised,
            Self::Validation(cause) => cause.code(),
            Self::Infrastructure(_) => ErrorCode::Internal,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn it_should_give_every_playbook_error_its_own_code() {
        let codes: Vec<ErrorCode> = [
            PlaybookError::NotDeclared(Phase::Building),
            PlaybookError::NotFound(name()),
            PlaybookError::WrongPhase {
                name: name(),
                written_for: Phase::Planning,
                declared_for: Phase::Building,
            },
            PlaybookError::NotInitialised,
            PlaybookError::Validation(ValidationError("bad".to_string())),
            PlaybookError::Infrastructure(anyhow::anyhow!("disk full")),
        ]
        .iter()
        .map(Coded::code)
        .collect();

        assert_eq!(
            codes,
            vec![
                ErrorCode::PlaybookNotDeclared,
                ErrorCode::PlaybookNotFound,
                ErrorCode::PlaybookWrongPhase,
                ErrorCode::NotInitialised,
                ErrorCode::InvalidInput,
                ErrorCode::Internal,
            ]
        );
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len());
    }

    fn name() -> PlaybookName {
        PlaybookName::new("rust-audit").unwrap()
    }
}
