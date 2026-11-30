use super::playbook_name::PlaybookName;
use crate::domain::shared::errors::ValidationError;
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
