use std::fmt;

use serde::{Deserialize, Serialize};

use super::readiness_view::ReadinessView;
use crate::domain::services::factory_initialiser::Initialisation;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitView {
    pub created: bool,
    pub base_branch: String,
    pub config_file: String,
    /// The project's readiness once `init` is done.
    pub readiness: ReadinessView,
}

impl InitView {
    pub fn new(
        initialisation: Initialisation,
        readiness: ReadinessView,
        paths: &FactoryPaths,
    ) -> Self {
        let config_file = paths.config_file().display().to_string();
        match initialisation {
            Initialisation::Created(config) => Self {
                created: true,
                base_branch: config.base_branch,
                config_file,
                readiness,
            },
            Initialisation::AlreadyInitialised(config) => Self {
                created: false,
                base_branch: config.base_branch,
                config_file,
                readiness,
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
            )?;
        } else {
            writeln!(
                f,
                "already initialised with base branch '{}'",
                self.base_branch
            )?;
        }
        if self.readiness.ready {
            return Ok(());
        }
        writeln!(f, "not ready to run tasks yet:")?;
        self.readiness
            .missing
            .iter()
            .try_for_each(|item| writeln!(f, "  - {item}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_say_where_to_declare_the_commands_after_initialising() {
        let view = InitView {
            created: true,
            ..init()
        };

        assert_eq!(
            view.to_string(),
            "initialised with base branch 'main'; declare the build, test and lint commands in \
             /home/me/.factory/todo-cli/config.toml\n"
        );
    }

    #[test]
    fn it_should_say_the_factory_was_already_initialised() {
        assert_eq!(
            init().to_string(),
            "already initialised with base branch 'main'\n"
        );
    }

    fn init() -> InitView {
        InitView {
            created: false,
            base_branch: "main".to_string(),
            config_file: "/home/me/.factory/todo-cli/config.toml".to_string(),
            readiness: ReadinessView {
                ready: true,
                missing: vec![],
            },
        }
    }
}
