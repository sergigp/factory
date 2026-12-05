use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::domain::agent::mcp_server::McpServer;

const CLAUDE_CONFIG: &str = ".claude.json";
/// The MCP servers a repository shares with whoever works in it.
const PROJECT_MCP_CONFIG: &str = ".mcp.json";
const PROJECTS: &str = "projects";
const MCP_SERVERS: &str = "mcpServers";

pub trait McpServerRepository: Send + Sync {
    /// The server Claude Code defines under `name`: local scope, then the
    /// repository's `.mcp.json`, then user scope. A missing file defines
    /// none; one that is not JSON fails.
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>>;
}

/// Reads the MCP servers Claude Code itself would load for the repository.
pub struct ClaudeMcpServerRepository {
    /// `.claude.json`.
    claude_config: PathBuf,
    /// The main checkout: its key under `projects`, and where `.mcp.json` is.
    repository: PathBuf,
}

impl ClaudeMcpServerRepository {
    pub fn new(claude_config: PathBuf, repository: PathBuf) -> Self {
        Self {
            claude_config,
            repository,
        }
    }

    /// With `.claude.json` where Claude Code keeps it on this machine.
    pub fn on_this_machine(repository: PathBuf) -> Self {
        Self::new(
            claude_config_file(
                std::env::var_os("CLAUDE_CONFIG_DIR"),
                std::env::var_os("HOME"),
            ),
            repository,
        )
    }
}

impl McpServerRepository for ClaudeMcpServerRepository {
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>> {
        let claude_config = read_json(&self.claude_config)?;
        let project_file = read_json(&self.repository.join(PROJECT_MCP_CONFIG))?;
        let repository = self.repository.display().to_string();
        let local = &claude_config[PROJECTS][&repository][MCP_SERVERS][name];
        let project = &project_file[MCP_SERVERS][name];
        let user = &claude_config[MCP_SERVERS][name];
        Ok([local, project, user]
            .into_iter()
            .find(|definition| !definition.is_null())
            .map(|definition| McpServer {
                name: name.to_string(),
                definition: definition.clone(),
            }))
    }
}

/// The JSON in the file, or `null` when there is no file.
fn read_json(path: &Path) -> anyhow::Result<serde_json::Value> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .with_context(|| format!("{} is not valid JSON", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(serde_json::Value::Null),
        Err(error) => Err(error).with_context(|| format!("could not read {}", path.display())),
    }
}

/// `$CLAUDE_CONFIG_DIR/.claude.json` when set, else `$HOME/.claude.json`.
fn claude_config_file(config_dir: Option<OsString>, home: Option<OsString>) -> PathBuf {
    PathBuf::from(config_dir.or(home).unwrap_or_default()).join(CLAUDE_CONFIG)
}

/// MCP servers held in memory: the ones it is given, or a config that
/// cannot be read.
#[cfg(any(test, feature = "test-support"))]
pub struct FakeMcpServerRepository {
    servers: Vec<McpServer>,
    problem: Option<String>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeMcpServerRepository {
    pub fn with(servers: Vec<McpServer>) -> Self {
        Self {
            servers,
            problem: None,
        }
    }

    pub fn empty() -> Self {
        Self::with(vec![])
    }

    /// A config that cannot be read, for this reason.
    pub fn unreadable(problem: &str) -> Self {
        Self {
            servers: vec![],
            problem: Some(problem.to_string()),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl McpServerRepository for FakeMcpServerRepository {
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>> {
        if let Some(problem) = &self.problem {
            anyhow::bail!("{problem}");
        }
        Ok(self
            .servers
            .iter()
            .find(|server| server.name == name)
            .cloned())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;

    use super::*;

    const REPOSITORY: &str = "/code/todo-cli";

    #[test]
    fn it_should_find_a_server_of_the_local_scope_first() {
        let dir = tempfile::tempdir().unwrap();
        let claude_config = write_json(
            dir.path(),
            CLAUDE_CONFIG,
            &json!({
                "mcpServers": {"playwright": {"command": "user"}},
                "projects": {REPOSITORY: {"mcpServers": {"playwright": {"command": "local"}}}},
            }),
        );
        let repository = ClaudeMcpServerRepository::new(claude_config, PathBuf::from(REPOSITORY));

        assert_eq!(
            repository.find("playwright").unwrap(),
            Some(server("playwright", json!({"command": "local"})))
        );
    }

    fn server(name: &str, definition: serde_json::Value) -> McpServer {
        McpServer {
            name: name.to_string(),
            definition,
        }
    }

    fn write_json(dir: &Path, name: &str, content: &serde_json::Value) -> PathBuf {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content.to_string()).unwrap();
        path
    }
}
