# Design

## Review

- Decided (Q1): an invalid per-phase value (zero `timeout_minutes`, unknown MCP server) is a readiness item, like `[agent]`'s zero timeout today, not a config load error: the config still loads and shows.
- A phase's `allowed_tools` replaces `[agent]`'s; the programs of **all** declared checks and commands are still added in every phase, not only the phase's own, so a config without overrides keeps byte-identical `--allowedTools`.
- MCP definitions go inline in `--mcp-config` (JSON string), not a temp file: nothing with secrets left on disk; definitions read through a new port, so readiness and the run share one lookup (local scope, then `.mcp.json`, then user scope).
- The session record is the log's first line, written by the runner, not a `factory.jsonl` event: `cost-report.py` reads one file per session.
- New/changed types: `PhaseAgentConfig` (new), `AgentSettings` (new), `DeclaredMcpServer` (new), `McpServer` (new), port `McpServerRepository` + `ClaudeMcpServerRepository` (new), `PhaseAgentView` (new); `AgentConfig`, `PhaseConfig`, `FactoryConfig`, `AgentSession`, `ClaudeAgentRunner::new` (drops `model`), `ConfigView`, `Ports`, `ReadinessChecker::new`, `TaskRunner::new` (changed).
- Public API / stored files: `config.toml` gains optional `[<phase>.agent]` and keys `effort`, `tools`, `mcp_servers`; `config` JSON gains `phase_agents`; session logs gain a first `factory_session` line. Existing files read unchanged.
- Out of scope: lanes by task complexity, one agent across phases, playbook changes, `command` per phase, validating `model`/`effort`/`tools` values, a desktop config view (there is none).
- Assumptions: unset keys pass no flag; `tools = []` passes `--tools ""`; `mcp_servers = []` passes `--strict-mcp-config` alone; `.claude.json` is `$CLAUDE_CONFIG_DIR/.claude.json` or `$HOME/.claude.json`; `scripts/cost-report.py` is committed here from the untracked copy and its log-name regex also accepts `-<n>` logs; the report's model is the record's, else the session's reported model, else `unknown`.
- Risks: the untracked `scripts/cost-report.py` in the main checkout blocks pulling this change until it is moved away; inline MCP definitions (with any env secrets) are visible in the process list while the agent runs; serde_json sorts a definition's own keys (no `preserve_order`), harmless JSON-wise.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Agent settings, from the config to the session (green = new, yellow = changed)
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  class FactoryConfig:::changed
  class AgentConfig:::changed
  class PhaseConfig:::changed
  class PhaseAgentConfig:::new
  class AgentSettings:::new
  class DeclaredMcpServer:::new
  class AgentSession:::changed
  class McpServer:::new
  class McpServerRepository:::new
  class ClaudeMcpServerRepository:::new
  class ClaudeAgentRunner:::changed
  class ConfigView:::changed
  class PhaseAgentView:::new
  FactoryConfig *-- AgentConfig
  FactoryConfig *-- PhaseConfig
  PhaseConfig *-- PhaseAgentConfig
  FactoryConfig ..> AgentSettings : agent_settings(phase)
  FactoryConfig ..> DeclaredMcpServer : declared_mcp_servers()
  AgentSession o-- McpServer
  McpServerRepository <|.. ClaudeMcpServerRepository
  McpServerRepository ..> McpServer
  ClaudeAgentRunner ..> AgentSession
  ConfigView *-- PhaseAgentView
  PhaseAgentView ..> AgentSettings
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/config/agent_config.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_command")]
    pub command: String,
    #[serde(default = "default_timeout_minutes")]
    pub timeout_minutes: u64,
    #[serde(default = "default_allowed_tools")]
    pub allowed_tools: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Passed as `--effort`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// The built-in tools the session loads, passed as `--tools`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    /// The MCP servers the session loads, by name; set, only those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<String>>,
}
// `check_timeout` is removed: `FactoryConfig::invalid_agent_values` replaces it.
```

```rust
// crates/factory-core/src/domain/config/phase_agent_config.rs
/// What a phase's `agent` table overrides of `[agent]`: each key set
/// replaces `[agent]`'s, each key left out keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseAgentConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<String>>,
}

impl PhaseAgentConfig {
    pub fn is_empty(&self) -> bool;
}
```

```rust
// crates/factory-core/src/domain/config/phase_config.rs
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playbook: Option<String>,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub checks: IndexMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// `[<phase>.agent]`.
    #[serde(default, skip_serializing_if = "PhaseAgentConfig::is_empty")]
    pub agent: PhaseAgentConfig,
}

impl PhaseConfig {
    pub fn with_agent(self, agent: PhaseAgentConfig) -> Self;
    // `is_empty` also requires `agent.is_empty()`.
}
```

```rust
// crates/factory-core/src/domain/config/agent_settings.rs
/// A phase's agent settings once its `agent` table is laid over `[agent]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSettings {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub timeout_minutes: u64,
    /// The phase's allowed tools in effect: its list, then the programs of
    /// every declared check and command.
    pub allowed_tools: Vec<String>,
    pub tools: Option<Vec<String>>,
    pub mcp_servers: Option<Vec<String>>,
}
```

```rust
// crates/factory-core/src/domain/config/declared_mcp_server.rs
/// An MCP server named in an `mcp_servers`, with the table that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredMcpServer {
    pub name: String,
    /// `[agent]` or `[<phase>.agent]`.
    pub table: String,
}
```

```rust
// crates/factory-core/src/domain/config/factory_config.rs
impl FactoryConfig {
    /// The agent settings of the phase: its `agent` table over `[agent]`.
    /// A phase without a table of its own gets `[agent]`'s.
    pub fn agent_settings(&self, phase: Phase) -> AgentSettings;
    /// `[agent]`'s allowed tools in effect (unchanged).
    pub fn allowed_tools(&self) -> Vec<String>;
    /// "`timeout_minutes` under [<table>] must be at least 1" for each
    /// zero timeout, `[agent]` first, then the phases in order.
    pub fn invalid_agent_values(&self) -> Vec<String>;
    /// Every name of every `mcp_servers`, `[agent]` first, then the phases
    /// in order, each in the order written.
    pub fn declared_mcp_servers(&self) -> Vec<DeclaredMcpServer>;
    // private: fn allowed_tools_from(&self, listed: &[String]) -> Vec<String>;
    // private: fn agent_tables(&self) -> Vec<(String, PhaseAgentConfig)>;
}
```

```rust
// crates/factory-core/src/domain/agent/mcp_server.rs
/// An MCP server as Claude Code's config defines it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    /// The server's entry under `mcpServers`, as written.
    pub definition: serde_json::Value,
}
```

```rust
// crates/factory-core/src/domain/agent/agent_session.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    pub slug: TaskSlug,
    pub phase: Phase,
    pub worktree: PathBuf,
    pub task_dir: PathBuf,
    pub prompt: String,
    pub allowed_tools: Vec<String>,
    pub timeout: Duration,
    pub log: PathBuf,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub tools: Option<Vec<String>>,
    /// Set: the session loads only these, in this order.
    pub mcp_servers: Option<Vec<McpServer>>,
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_mcp_server_repository.rs
pub trait McpServerRepository: Send + Sync {
    /// The server Claude Code defines under `name`: local scope, then the
    /// repository's `.mcp.json`, then user scope. A missing file defines
    /// none; one that is not JSON fails.
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>>;
}

pub struct ClaudeMcpServerRepository {
    /// `.claude.json`.
    claude_config: PathBuf,
    /// The main checkout: its key under `projects`, and where `.mcp.json` is.
    repository: PathBuf,
}

impl ClaudeMcpServerRepository {
    pub fn new(claude_config: PathBuf, repository: PathBuf) -> Self;
    /// With `.claude.json` where Claude Code keeps it on this machine.
    pub fn on_this_machine(repository: PathBuf) -> Self;
}

impl McpServerRepository for ClaudeMcpServerRepository {
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>>;
}

/// `$CLAUDE_CONFIG_DIR/.claude.json` when set, else `$HOME/.claude.json`.
fn claude_config_file(config_dir: Option<OsString>, home: Option<OsString>) -> PathBuf;

#[cfg(any(test, feature = "test-support"))]
pub struct FakeMcpServerRepository {
    servers: Vec<McpServer>,
    problem: Option<String>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeMcpServerRepository {
    pub fn with(servers: Vec<McpServer>) -> Self;
    pub fn empty() -> Self;
    pub fn unreadable(problem: &str) -> Self;
}
```

```rust
// crates/factory-core/src/infrastructure/repositories/claude_agent_runner.rs
pub struct ClaudeAgentRunner {
    command: String,
    host: AgentHost,
}

impl ClaudeAgentRunner {
    pub fn new(command: impl Into<String>) -> Self;
}

/// The log's first line.
#[derive(Serialize)]
struct SessionRecord<'a> {
    #[serde(rename = "type")]
    kind: &'static str, // "factory_session"
    phase: Phase,
    model: Option<&'a str>,
    effort: Option<&'a str>,
    tools: Option<&'a [String]>,
    mcp_servers: Option<Vec<&'a str>>,
}

impl ClaudeAgentRunner {
    // private, after the trait methods:
    fn arguments(&self, session: &AgentSession) -> Vec<OsString>;
}
fn write_session_record(log: &mut File, session: &AgentSession) -> anyhow::Result<()>;
/// `{"mcpServers": {...}}`, the servers in the order given (an `IndexMap`).
fn mcp_config(servers: &[McpServer]) -> String;
```

```rust
// crates/factory-core/src/domain/services/readiness_checker.rs
impl ReadinessChecker {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        project: String,
        root: PathBuf,
        configs: Arc<dyn ConfigRepository>,
        playbooks: PlaybookFinder,
        agents: Arc<dyn AgentRunner>,
        pull_requests: Arc<dyn PullRequestRepository>,
        programs: Arc<dyn ProgramFinder>,
        mcp_servers: Arc<dyn McpServerRepository>,
    ) -> Self;
}
// private: fn missing_mcp_servers(&self, config: &FactoryConfig) -> Vec<String>;
```

```rust
// crates/factory-core/src/domain/services/task_runner.rs
impl TaskRunner {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tasks: Arc<dyn TaskRepository>,
        configs: Arc<dyn ConfigRepository>,
        advancer: TaskAdvancer,
        agents: Arc<dyn AgentRunner>,
        mcp_servers: Arc<dyn McpServerRepository>,
        task_log: Arc<dyn TaskLogRepository>,
        readiness: ReadinessChecker,
        locks: TaskLocks,
        paths: FactoryPaths,
        clock: Arc<dyn Clock>,
    ) -> Self;
}
// private: fn mcp_definitions(&self, names: Option<&[String]>, table: &str) -> Result<Option<Vec<McpServer>>, TaskError>;
// `table` (the phase's own table when it names servers, else `agent`) only names the table in the error.
```

```rust
// crates/factory-core/src/views/phase_agent_view.rs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseAgentView {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub timeout_minutes: u64,
    pub allowed_tools: Vec<String>,
    pub tools: Option<Vec<String>>,
    pub mcp_servers: Option<Vec<String>>,
}

impl From<AgentSettings> for PhaseAgentView {
    fn from(settings: AgentSettings) -> Self;
}
```

```rust
// crates/factory-core/src/views/config_view.rs
pub struct ConfigView {
    // ...every field as today...
    /// Each agent phase's settings, by phase name, in phase order.
    pub phase_agents: IndexMap<String, PhaseAgentView>,
}
```

```rust
// crates/factory-core/src/wiring.rs
pub struct Ports {
    // ...every field as today...
    pub mcp_servers: Arc<dyn McpServerRepository>,
}
// MachineWiring::ports: ClaudeAgentRunner::new(agent.command),
//   mcp_servers: ClaudeMcpServerRepository::on_this_machine(paths.root().to_path_buf())
```

```python
# scripts/cost-report.py
def session_of(path): ...   # also reads the `factory_session` line into s["model"]
def model_of(s): ...        # the record's model, else the reported one, else "unknown"
def model_shares(sessions, cost): ...  # "sonnet 80% · opus 20%"
```

## Call Stack

Run (`TaskRunnerApi::run`):

1. `TaskRunner::drive` → `ReadinessChecker::ensure_ready()` → `check()`:
   `config.invalid_agent_values()` after the `[agent]` command and `gh` items, then
   `missing_mcp_servers(&config)` → `config.declared_mcp_servers()` →
   `mcp_servers.find(&declared.name)` per name (only when some table names one;
   a read failure gives one "could not read Claude Code's MCP config: …" item), then
   `missing_programs`, `missing_playbooks`.
2. `TaskRunner::run_phase(task)` → `session_for(task)` →
   `config.agent_settings(task.phase)` → `mcp_definitions(settings.mcp_servers)` →
   `mcp_servers.find(name)` per name (a name not found fails with the readiness sentence)
   → `AgentSession { allowed_tools, timeout: minutes(settings.timeout_minutes), model,
   effort, tools, mcp_servers, .. }`.
3. `agents.run(&session)` → `ClaudeAgentRunner::spawn(session)` → `create_log(session)`
   → `write_session_record(&mut log, session)` → `Command::new(command)
   .args(self.arguments(session))`: fixed arguments, `--model`, `--effort`, `--tools`,
   `--strict-mcp-config`, `--mcp-config mcp_config(servers)`.

Config query (`Query::Config`):

1. `ConfigFinder::find` → `ConfigView::from(config)` → `config.allowed_tools()` for
   `agent_allowed_tools`; for each of `Phase::ALL` with a playbook:
   `PhaseAgentView::from(config.agent_settings(phase))` into `phase_agents`.
2. `ConfigView`'s `Display` → after `agent may use:`, per phase `<phase> agent:` and
   `<phase> may use:`.

Cost report: `main` → `session_of(log)` (reads `factory_session` model) → per phase
`model_shares(phase sessions, phase cost)` → "Models" column of the per-phase table.

## Test Plan

1. Through the entry point

   `crates/factory-cli/src/cli/config.rs` (the `config` command):
   - `it_should_show_each_phases_agent_settings` — `[agent] model = "opus"` and `[building.agent]` with model `sonnet`, effort `medium`, timeout 90, tools, `mcp_servers = []`: whole `ConfigView` with `phase_agents` (building overridden, planning/verification/publishing = `[agent]`'s with `allowed_tools` = `agent_allowed_tools`).
   - `it_should_read_a_phases_agent_table_from_the_config_file` — raw TOML `[agent] mcp_servers = ["playwright"]`, `[building.agent] mcp_servers = []`, `tools = []`: building `Some([])` for both, planning `mcp_servers` `["playwright"]` and `tools` `None`.
   - `it_should_replace_the_allowed_tools_of_a_phase_that_declares_its_own` — `[building.agent] allowed_tools = ["Read", "Bash(npm *)"]` with `test = "cargo test"`: building `Read, Bash(npm *), Bash(cargo *)`, planning `[agent]`'s list plus `Bash(cargo *)`.
   - `it_should_ignore_a_command_under_a_phases_agent_table` — raw TOML `[building.agent] command = "other"`: `agent_command` stays `claude`, config loads.
   - `it_should_show_a_config_whose_agent_values_are_invalid` — `[building.agent] timeout_minutes = 0`, `mcp_servers = ["nope"]`: `Ok` view with those values.

   `crates/factory-core/src/domain/services/readiness_checker.rs` (the repository tests readiness here):
   - `it_should_list_a_zero_timeout_of_each_agent_table_in_order` — `[agent]` and `[building.agent]` zero: both sentences, `[agent]` first, after the `gh` item.
   - `it_should_list_each_mcp_server_claude_code_does_not_define` — `[building.agent] mcp_servers = ["playwright", "nope"]`, fake defines `playwright`: one item naming `nope` and `[building.agent]`.
   - `it_should_list_an_unreadable_mcp_config_once` — two tables name servers, fake unreadable: one "could not read Claude Code's MCP config: …" item.
   - `it_should_not_read_the_mcp_config_if_no_table_names_a_server` — `mcp_servers = []` only, fake unreadable: ready.

   `crates/factory-core/src/domain/services/task_runner.rs` (the repository tests runs here):
   - `it_should_start_every_agent_with_the_shared_settings_without_phase_tables` — no tables: every session has `[agent]`'s model, no effort/tools/MCP, `allowed_tools == config.allowed_tools()`, timeout 60 minutes.
   - `it_should_start_each_phases_agent_with_its_own_settings` — building sonnet/medium/90/`mcp_servers = []`: building session has them, verification and publishing sessions have `[agent]`'s.
   - `it_should_give_a_session_its_mcp_servers_in_the_order_written` — publishing `mcp_servers = ["b", "a"]`, fake defines both: session `mcp_servers` `[b, a]` with their definitions.
   - `it_should_refuse_to_run_with_a_zero_timeout_in_a_phases_agent_table` — `[verification.agent] timeout_minutes = 0`, task in building: `project-not-ready` naming `[verification.agent]`, no agent started, task unchanged.

2. Real adapters

   `ClaudeAgentRunner` (`claude_agent_runner.rs`, stand-in shell script printing its arguments):
   - `it_should_run_the_agent_in_the_worktree_and_log_what_it_prints` (changed) — model now from the session; log starts with the session record line.
   - `it_should_pass_no_setting_flag_a_session_does_not_set` — no model/effort/tools/MCP: arguments end with `--add-dir <task dir>`, exactly today's.
   - `it_should_pass_the_sessions_effort_tools_and_mcp_servers_after_the_model` — order `--model`, `--effort`, `--tools Read,Bash`, `--strict-mcp-config`, `--mcp-config <json>`; the JSON parsed equals the expected `mcpServers` object with names in order.
   - `it_should_pass_only_strict_mcp_config_for_no_mcp_servers` — `Some(vec![])`: `--strict-mcp-config` last, no `--mcp-config`.
   - `it_should_pass_an_empty_tools_argument_for_no_tools` — `Some(vec![])`: `--tools` then `""`.
   - `it_should_start_the_log_with_the_sessions_settings` — first line is exactly `{"type":"factory_session","phase":"building","model":"sonnet","effort":"medium","tools":null,"mcp_servers":[]}`; the other tests that assert a whole log now expect it first.

   `ClaudeMcpServerRepository` (`claude_mcp_server_repository.rs`, real files in a temp dir):
   - `it_should_find_a_server_of_the_local_scope_first` — defined under `projects[<repo>]` and top level: local definition.
   - `it_should_find_a_server_of_the_project_file` — only in `<repo>/.mcp.json`.
   - `it_should_find_a_server_of_the_user_scope` — only top-level `mcpServers`.
   - `it_should_find_nothing_without_the_files` — neither file: `Ok(None)`.
   - `it_should_fail_to_read_a_config_that_is_not_json` — `.claude.json` = `{`: `Err` naming the file.
   - `it_should_take_the_claude_config_dir_over_home` — `claude_config_file(Some("/c"), Some("/h"))` = `/c/.claude.json`, `(None, Some("/h"))` = `/h/.claude.json`.

3. Below the entry point
   - `views/config_view.rs` (after `it_should_show_a_config_whose_agent_values_are_invalid`): `it_should_show_each_phases_agent_in_the_text_form` — the lines of the "Phase agents in the text form" scenario; the two existing text tests gain the four phases' lines.

4. End to end (`e2e-tests/`)
   - `happy-path.spec.js` (step added) — config with `[building.agent] model = "sonnet"`, `effort = "medium"`, `mcp_servers = []`: the stand-in agent's recorded building arguments end with `--model sonnet --effort medium --strict-mcp-config`, planning's have no `--model`, and the building log's first line is its `factory_session` record.
