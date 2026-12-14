use std::path::Path;

use anyhow::Context;
use factory_core::wiring::DEFAULT_HEAVY_SLOTS;
use serde::Deserialize;

/// The server's configuration file, in the factory's home.
const FILE: &str = "server.toml";

/// How many agents the scheduler starts at once when nothing says.
const DEFAULT_MAX_AGENTS: usize = 3;

/// How many seconds pass between two timed passes of the scheduler when
/// nothing says.
const DEFAULT_PASS_INTERVAL_SECS: u64 = 10;

/// The most seconds `pass_interval_secs` may be: a task freed outside the
/// server waits at most this long to start.
const MAX_PASS_INTERVAL_SECS: u64 = 3600;

/// What `server.toml` says under `[server]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// How many agents the scheduler starts at once. A task started by
    /// name (`run`) does not wait for a place, but takes one while it runs:
    /// the queue waits for it as for any other run.
    pub max_agents: usize,
    /// How many seconds pass between two passes of the scheduler over the
    /// queue that nothing asked for: a task freed outside the server is
    /// started by the next one.
    pub pass_interval_secs: u64,
    /// The origins (`scheme://host[:port]`) whose web pages may call the
    /// server, on top of the ones that always may: the desktop app's
    /// window, the front end's development server and the server's own
    /// pages.
    pub allowed_origins: Vec<String>,
    /// The names the server may be reached by, on top of its addresses
    /// and `localhost`: the machine's name on the tailnet. Without the
    /// port.
    pub allowed_hosts: Vec<String>,
    /// Gates and `factory heavy` runs that may run their commands at once
    /// on the machine. 0 refused.
    pub heavy_slots: usize,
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
            pass_interval_secs: DEFAULT_PASS_INTERVAL_SECS,
            allowed_origins: Vec::new(),
            allowed_hosts: Vec::new(),
            heavy_slots: DEFAULT_HEAVY_SLOTS,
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
        if config.server.pass_interval_secs == 0 {
            anyhow::bail!(
                "`pass_interval_secs` is 0 in {}: the scheduler would pass over the queue \
                 without pause; give it at least 1",
                file.display()
            );
        }
        if config.server.pass_interval_secs > MAX_PASS_INTERVAL_SECS {
            anyhow::bail!(
                "`pass_interval_secs` is {} in {}: a task freed outside the server would wait \
                 that long to start; give it at most {MAX_PASS_INTERVAL_SECS}",
                config.server.pass_interval_secs,
                file.display()
            );
        }
        if config.server.heavy_slots == 0 {
            anyhow::bail!(
                "`heavy_slots` is 0 in {}: no gate would ever run; give it at least 1",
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

        assert_eq!(config, some_config(3));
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

        assert_eq!(config, some_config(5));
    }

    #[test]
    fn it_should_allow_the_origins_and_the_names_the_file_adds() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\nallowed_origins = [\"https://lab.example.ts.net\"]\nallowed_hosts = \
             [\"lab.example.ts.net\"]\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(
            config,
            ServerConfig {
                allowed_origins: vec!["https://lab.example.ts.net".to_string()],
                allowed_hosts: vec!["lab.example.ts.net".to_string()],
                ..some_config(3)
            }
        );
    }

    #[test]
    fn it_should_use_the_default_for_what_the_file_leaves_out() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("server.toml"), "").unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, some_config(3));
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
    fn it_should_pass_every_ten_seconds_by_default() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\nmax_agents = 2\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, some_config(2));
    }

    #[test]
    fn it_should_read_the_pass_interval() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\npass_interval_secs = 30\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(
            config,
            ServerConfig {
                pass_interval_secs: 30,
                ..some_config(3)
            }
        );
    }

    #[test]
    fn it_should_refuse_a_pass_interval_of_zero() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("server.toml");
        std::fs::write(&file, "[server]\npass_interval_secs = 0\n").unwrap();

        let error = ServerConfig::find(home.path()).map_err(|error| error.to_string());

        assert_eq!(
            error,
            Err(format!(
                "`pass_interval_secs` is 0 in {}: the scheduler would pass over the queue \
                 without pause; give it at least 1",
                file.display()
            ))
        );
    }

    #[test]
    fn it_should_refuse_a_pass_interval_over_an_hour() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("server.toml");
        std::fs::write(&file, "[server]\npass_interval_secs = 3601\n").unwrap();

        let error = ServerConfig::find(home.path()).map_err(|error| error.to_string());

        assert_eq!(
            error,
            Err(format!(
                "`pass_interval_secs` is 3601 in {}: a task freed outside the server would wait \
                 that long to start; give it at most 3600",
                file.display()
            ))
        );
    }

    #[test]
    fn it_should_read_a_pass_interval_of_an_hour() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\npass_interval_secs = 3600\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(
            config,
            ServerConfig {
                pass_interval_secs: 3600,
                ..some_config(3)
            }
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

    #[test]
    fn it_should_have_one_heavy_slot_by_default() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("server.toml"), "[server]\n").unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(config, some_config(3));
    }

    #[test]
    fn it_should_have_as_many_heavy_slots_as_the_file_says() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("server.toml"),
            "[server]\nheavy_slots = 2\n",
        )
        .unwrap();

        let config = ServerConfig::find(home.path()).unwrap();

        assert_eq!(
            config,
            ServerConfig {
                heavy_slots: 2,
                ..some_config(3)
            }
        );
    }

    #[test]
    fn it_should_fail_to_read_zero_heavy_slots() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("server.toml");
        std::fs::write(&file, "[server]\nheavy_slots = 0\n").unwrap();

        let error = ServerConfig::find(home.path()).map_err(|error| error.to_string());

        assert_eq!(
            error,
            Err(format!(
                "`heavy_slots` is 0 in {}: no gate would ever run; give it at least 1",
                file.display()
            ))
        );
    }

    fn some_config(max_agents: usize) -> ServerConfig {
        ServerConfig {
            max_agents,
            pass_interval_secs: 10,
            allowed_origins: vec![],
            allowed_hosts: vec![],
            heavy_slots: 1,
        }
    }
}
