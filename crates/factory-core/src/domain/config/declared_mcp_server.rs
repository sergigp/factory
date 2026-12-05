/// An MCP server named in an `mcp_servers`, with the table that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredMcpServer {
    pub name: String,
    /// `[agent]` or `[<phase>.agent]`.
    pub table: String,
}
