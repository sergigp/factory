use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::playbook::errors::PlaybookError;
use crate::domain::playbook::playbook::Playbook;
use crate::domain::playbook::playbook_name::PlaybookName;
use crate::domain::task::phase::Phase;
use crate::infrastructure::repositories::file_playbook_repository::PlaybookRepository;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

#[derive(Clone)]
pub struct PlaybookFinder {
    configs: Arc<dyn ConfigRepository>,
    playbooks: Arc<dyn PlaybookRepository>,
}

impl PlaybookFinder {
    pub fn new(configs: Arc<dyn ConfigRepository>, playbooks: Arc<dyn PlaybookRepository>) -> Self {
        Self { configs, playbooks }
    }
}

pub trait PlaybookFinderApi: Send + Sync {
    /// The playbook the project declared for the phase, or `None` for a
    /// phase where no agent works. Fails if the phase has none declared, if
    /// the declared one does not exist, or if it was written for another
    /// phase: there is no built-in fallback.
    fn find(&self, phase: Phase) -> Result<Option<Playbook>, PlaybookError>;
}

impl PlaybookFinderApi for PlaybookFinder {
    fn find(&self, phase: Phase) -> Result<Option<Playbook>, PlaybookError> {
        if !phase.has_playbook() {
            return Ok(None);
        }
        let config = self.find_config()?;
        let name = declared_name(&config, phase)?;
        let playbook = self.find_playbook(name)?;
        ensure_written_for(playbook, phase).map(Some)
    }
}

impl PlaybookFinder {
    fn find_config(&self) -> Result<FactoryConfig, PlaybookError> {
        self.configs.find()?.ok_or(PlaybookError::NotInitialised)
    }

    fn find_playbook(&self, name: PlaybookName) -> Result<Playbook, PlaybookError> {
        self.playbooks
            .find(&name)?
            .ok_or(PlaybookError::NotFound(name))
    }
}

fn declared_name(config: &FactoryConfig, phase: Phase) -> Result<PlaybookName, PlaybookError> {
    let declared = config
        .playbook_for(phase)
        .ok_or(PlaybookError::NotDeclared(phase))?;
    Ok(PlaybookName::new(declared)?)
}

fn ensure_written_for(playbook: Playbook, phase: Phase) -> Result<Playbook, PlaybookError> {
    if playbook.is_for(phase) {
        Ok(playbook)
    } else {
        Err(PlaybookError::WrongPhase {
            name: playbook.name,
            written_for: playbook.phase,
            declared_for: phase,
        })
    }
}
