use std::ffi::OsString;
use std::path::PathBuf;

use crate::domain::agent::mcp_server::McpServer;

const CLAUDE_CONFIG: &str = ".claude.json";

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
    fn find(&self, _name: &str) -> anyhow::Result<Option<McpServer>> {
        Ok(None)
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
