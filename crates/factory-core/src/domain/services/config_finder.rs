use std::sync::Arc;

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::errors::TaskError;
use crate::infrastructure::repositories::toml_config_repository::ConfigRepository;

pub struct ConfigFinder {
    configs: Arc<dyn ConfigRepository>,
}

impl ConfigFinder {
    pub fn new(configs: Arc<dyn ConfigRepository>) -> Self {
        Self { configs }
    }
}

pub trait ConfigFinderApi: Send + Sync {
    /// The configuration in effect for this repository.
    fn find(&self) -> Result<FactoryConfig, TaskError>;
}

impl ConfigFinderApi for ConfigFinder {
    fn find(&self) -> Result<FactoryConfig, TaskError> {
        self.configs.find()?.ok_or(TaskError::NotInitialised)
    }
}
