use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::Deserialize;

use super::error::CliError;

/// The variable that names the factory server.
pub use factory_server::SERVER_VARIABLE;

/// Where the server is when nothing says otherwise: this machine.
const DEFAULT_SERVER: &str = "http://127.0.0.1:7777";

/// The factory server the command line talks to, and what said so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerAddress {
    pub url: String,
    pub source: AddressSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressSource {
    /// `FACTORY_SERVER`.
    Variable,
    /// `server` in the client's configuration file.
    ConfigFile(PathBuf),
    Default,
}

/// The client's configuration file, `~/.config/factory/client.toml`.
#[derive(Debug, Default, Deserialize)]
struct ClientConfig {
    #[serde(default)]
    server: Option<String>,
}

impl ServerAddress {
    /// The server of this user: `FACTORY_SERVER`, else `server` in
    /// `~/.config/factory/client.toml`, else this machine.
    pub fn find() -> Result<Self, CliError> {
        Self::resolve(std::env::var(SERVER_VARIABLE).ok(), &config_file())
    }

    /// The server named by the variable's value, else by the configuration
    /// file, else the default one. An address without a scheme is HTTP.
    pub fn resolve(variable: Option<String>, config_file: &Path) -> Result<Self, CliError> {
        let named = |value: Option<String>| value.filter(|value| !value.trim().is_empty());
        if let Some(url) = named(variable) {
            return Ok(Self::new(&url, AddressSource::Variable));
        }
        Ok(match named(configured(config_file)?) {
            Some(url) => Self::new(&url, AddressSource::ConfigFile(config_file.to_path_buf())),
            None => Self::new(DEFAULT_SERVER, AddressSource::Default),
        })
    }

    pub fn new(url: &str, source: AddressSource) -> Self {
        let url = url.trim().trim_end_matches('/');
        let url = if url.contains("://") {
            url.to_string()
        } else {
            format!("http://{url}")
        };
        Self { url, source }
    }
}

impl fmt::Display for AddressSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Variable => write!(f, "from {SERVER_VARIABLE}"),
            Self::ConfigFile(file) => write!(f, "from `server` in {}", file.display()),
            Self::Default => write!(f, "the default address"),
        }
    }
}

pub fn config_file() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/factory/client.toml")
}

/// What the configuration file says the server is. No file says nothing.
fn configured(config_file: &Path) -> Result<Option<String>, CliError> {
    if !config_file.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(config_file)
        .with_context(|| format!("could not read {}", config_file.display()))?;
    let config: ClientConfig = toml::from_str(&text)
        .with_context(|| format!("could not read {}", config_file.display()))?;
    Ok(config.server)
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_core::domain::shared::error_code::ErrorCode;

    #[test]
    fn it_should_use_this_machine_by_default() {
        let dir = tempfile::tempdir().unwrap();

        let address = ServerAddress::resolve(None, &dir.path().join("client.toml"));

        assert_eq!(
            address,
            Ok(ServerAddress {
                url: "http://127.0.0.1:7777".to_string(),
                source: AddressSource::Default,
            })
        );
    }

    #[test]
    fn it_should_use_the_server_of_the_configuration_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("client.toml");
        std::fs::write(&file, "server = \"http://lab:7777/\"\n").unwrap();

        let address = ServerAddress::resolve(None, &file);

        assert_eq!(
            address,
            Ok(ServerAddress {
                url: "http://lab:7777".to_string(),
                source: AddressSource::ConfigFile(file),
            })
        );
    }

    #[test]
    fn it_should_prefer_the_variable_to_the_configuration_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("client.toml");
        std::fs::write(&file, "server = \"http://lab:7777\"\n").unwrap();

        let address = ServerAddress::resolve(Some("100.64.0.1:7777".to_string()), &file);

        assert_eq!(
            address,
            Ok(ServerAddress {
                url: "http://100.64.0.1:7777".to_string(),
                source: AddressSource::Variable,
            })
        );
    }

    #[test]
    fn it_should_ignore_an_empty_variable() {
        let dir = tempfile::tempdir().unwrap();

        let address = ServerAddress::resolve(Some(String::new()), &dir.path().join("client.toml"));

        assert_eq!(
            address,
            Ok(ServerAddress {
                url: "http://127.0.0.1:7777".to_string(),
                source: AddressSource::Default,
            })
        );
    }

    #[test]
    fn it_should_fail_if_the_configuration_file_cannot_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("client.toml");
        std::fs::write(&file, "server = 7777\n").unwrap();

        let address = ServerAddress::resolve(None, &file);

        assert_eq!(
            address,
            Err(CliError::new(
                ErrorCode::Internal,
                format!(
                    "could not read {}: TOML parse error at line 1, column 10\n  |\n1 | server = \
                     7777\n  |          ^^^^\ninvalid type: integer `7777`, expected a string\n",
                    file.display()
                )
            ))
        );
    }
}
