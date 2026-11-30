use std::fs;

use anyhow::Context;

use crate::domain::config::factory_config::FactoryConfig;
use crate::infrastructure::shared::factory_paths::FactoryPaths;

const GITIGNORE: &str = "# Local factory state: task records.\ntasks/\n";
const COMMANDS_HINT: &str = "\n# Commands the factory runs itself to check a task's gates, in the task's worktree.\n# [commands]\n# build = \"cargo build\"\n# test = \"cargo test\"\n# lint = \"cargo clippy -- -D warnings\"\n";

pub trait ConfigRepository: Send + Sync {
    fn find(&self) -> anyhow::Result<Option<FactoryConfig>>;
    fn save(&self, config: &FactoryConfig) -> anyhow::Result<()>;
}

/// Stores the configuration as `.factory/config.toml`, which is committed.
pub struct TomlConfigRepository {
    paths: FactoryPaths,
}

impl TomlConfigRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl ConfigRepository for TomlConfigRepository {
    fn find(&self) -> anyhow::Result<Option<FactoryConfig>> {
        let path = self.paths.config_file();
        if !path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("could not read {}", path.display()))?;
        toml::from_str(&content)
            .map(Some)
            .with_context(|| format!("could not parse {}", path.display()))
    }

    /// Also writes `.factory/.gitignore`, so the local state next to the
    /// configuration stays out of git.
    fn save(&self, config: &FactoryConfig) -> anyhow::Result<()> {
        let dir = self.paths.factory_dir();
        fs::create_dir_all(&dir).with_context(|| format!("could not create {}", dir.display()))?;
        let content = toml::to_string_pretty(config).context("could not serialise config")?;
        let hint = if config.commands.is_empty() {
            COMMANDS_HINT
        } else {
            ""
        };
        fs::write(self.paths.config_file(), format!("{content}{hint}"))
            .with_context(|| format!("could not write {}", self.paths.config_file().display()))?;
        fs::write(self.paths.gitignore_file(), GITIGNORE)
            .with_context(|| format!("could not write {}", self.paths.gitignore_file().display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::commands::Commands;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;

    #[test]
    fn it_should_find_a_saved_config() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        let config = FactoryConfig {
            base_branch: "trunk".to_string(),
            audit_command: Some("/rust:audit-change".to_string()),
            worktrees_dir: Some("~/.herdr/worktrees/todo-cli".to_string()),
            commands: Commands {
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: None,
            },
        };

        repository.save(&config).unwrap();

        assert_eq!(repository.find().unwrap(), Some(config));
    }

    #[test]
    fn it_should_find_a_saved_config_without_commands() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&FactoryConfig::initial()).unwrap();

        assert_eq!(repository.find().unwrap(), Some(FactoryConfig::initial()));
    }

    #[test]
    fn it_should_leave_the_commands_table_for_the_user_to_declare() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&FactoryConfig::initial()).unwrap();

        assert_eq!(
            fs::read_to_string(dir.paths().config_file()).unwrap(),
            format!("base_branch = \"main\"\n{COMMANDS_HINT}")
        );
    }

    #[test]
    fn it_should_find_nothing_if_not_initialised() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        assert_eq!(repository.find().unwrap(), None);
    }

    #[test]
    fn it_should_keep_local_state_out_of_git() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&FactoryConfig::initial()).unwrap();

        assert_eq!(
            fs::read_to_string(dir.paths().gitignore_file()).unwrap(),
            GITIGNORE
        );
    }
}
