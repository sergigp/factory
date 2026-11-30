use std::path::PathBuf;
use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Initialisation {
    Created(FactoryConfig),
    AlreadyInitialised(FactoryConfig),
}

pub struct FactoryInitialiser {
    configs: Arc<dyn ConfigRepository>,
    repository: PathBuf,
}

impl FactoryInitialiser {
    pub fn new(configs: Arc<dyn ConfigRepository>, repository: impl Into<PathBuf>) -> Self {
        Self {
            configs,
            repository: repository.into(),
        }
    }
}

pub trait FactoryInitialiserApi: Send + Sync {
    /// Sets the factory up for a repository. An existing configuration is kept.
    fn initialise(&self) -> Result<Initialisation, TaskError>;
}

impl FactoryInitialiserApi for FactoryInitialiser {
    fn initialise(&self) -> Result<Initialisation, TaskError> {
        match self.configs.find()? {
            Some(existing) => Ok(Initialisation::AlreadyInitialised(existing)),
            None => {
                let config = FactoryConfig::initial(&self.repository);
                self.configs.save(&config)?;
                Ok(Initialisation::Created(config))
            }
        }
    }
}
