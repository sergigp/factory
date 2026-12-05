/// An MCP server as Claude Code's config defines it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    /// The server's entry under `mcpServers`, as written.
    pub definition: serde_json::Value,
}
