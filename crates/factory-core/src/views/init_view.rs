use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::services::factory_initialiser::Initialisation;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitView {
    pub created: bool,
    pub base_branch: String,
    pub config_file: String,
}

impl InitView {
    pub fn new(initialisation: Initialisation, paths: &FactoryPaths) -> Self {
        let config_file = paths.config_file().display().to_string();
        match initialisation {
            Initialisation::Created(config) => Self {
                created: true,
                base_branch: config.base_branch,
                config_file,
            },
            Initialisation::AlreadyInitialised(config) => Self {
                created: false,
                base_branch: config.base_branch,
                config_file,
            },
        }
    }
}

impl fmt::Display for InitView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.created {
            writeln!(
                f,
                "initialised with base branch '{}'; declare the build, test and lint \
                 commands in {}",
                self.base_branch, self.config_file
            )
        } else {
            writeln!(
                f,
                "already initialised with base branch '{}'",
                self.base_branch
            )
        }
    }
}
