use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

/// The server's configuration file, in the factory's home.
const FILE: &str = "server.toml";

/// How many agents the scheduler starts at once when nothing says.
const DEFAULT_MAX_AGENTS: usize = 3;

/// What `server.toml` says under `[server]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// How many agents the scheduler starts at once. A task started by
    /// name (`run`) does not wait for a place.
    pub max_agents: usize,
}

#[derive(Debug, Default, Deserialize)]
struct ServerConfigFile {
    #[serde(default)]
    server: ServerConfig,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            max_agents: DEFAULT_MAX_AGENTS,
        }
    }
}

impl ServerConfig {
    /// The configuration in the factory's home `home`. No file is the
    /// default one.
    pub fn find(home: &Path) -> anyhow::Result<Self> {
        let file = home.join(FILE);
        if !file.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("could not read {}", file.display()))?;
        let config: ServerConfigFile =
            toml::from_str(&text).with_context(|| format!("could not read {}", file.display()))?;
        if config.server.max_agents == 0 {
            anyhow::bail!(
                "`max_agents` is 0 in {}: the server would never start an agent; give it at \
                 least 1, and pause the scheduler (`factory scheduler pause`) to start none",
                file.display()
            );
        }
        Ok(config.server)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_run_three_agents_at_once_by_default() {
        let home = tempfile::tempdir().unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, ServerConfig { max_agents: 3 });
    }

    #[test]
    fn it_should_run_as_many_agents_at_once_as_the_file_says() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\nmax_agents = 5\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, ServerConfig { max_agents: 5 });
    }

    #[test]
    fn it_should_use_the_default_for_what_the_file_leaves_out() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("server.toml"), "").unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, ServerConfig { max_agents: 3 });
    }

    #[test]
    fn it_should_fail_if_the_file_lets_no_agent_run() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("server.toml");
        std::fs::write(&file, "[server]\nmax_agents = 0\n").unwrap();

        let error = ServerConfig::find(home.path()).unwrap_err();

        assert_eq!(
            error.to_string(),
            format!(
                "`max_agents` is 0 in {}: the server would never start an agent; give it at \
                 least 1, and pause the scheduler (`factory scheduler pause`) to start none",
                file.display()
            )
        );
    }

    #[test]
    fn it_should_fail_if_the_file_cannot_be_read() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("server.toml");
        std::fs::write(&file, "[server]\nmax_agents = \"many\"\n").unwrap();

        let error = ServerConfig::find(home.path()).unwrap_err();

        assert_eq!(
            error.to_string(),
            format!("could not read {}", file.display())
        );
    }
}
