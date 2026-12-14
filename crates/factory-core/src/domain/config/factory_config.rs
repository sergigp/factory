use std::path::Path;

use anyhow::bail;
use serde::{Deserialize, Serialize};

use super::agent_config::AgentConfig;
use super::agent_settings::AgentSettings;
use super::commands::Commands;
use super::declared_mcp_server::DeclaredMcpServer;
use super::declared_program::DeclaredProgram;
use super::merging_config::MergingConfig;
use super::phase_agent_config::PhaseAgentConfig;
use super::phase_config::PhaseConfig;
use super::review_config::ReviewConfig;
use crate::domain::gate::check::Check;
use crate::domain::project::project::Project;
use crate::domain::task::phase::Phase;
use crate::domain::task::task_slug::TaskSlug;

const TASK: &str = "{task}";
/// The shell's word that negates a command's exit status.
const NEGATION: &str = "!";
/// First words the shell runs itself: no program to look up.
const SHELL_BUILTINS: [&str; 32] = [
    "cd", "export", "set", "unset", "source", ".", ":", "exec", "eval", "exit", "command", "type",
    "time", "read", "trap", "wait", "umask", "ulimit", "alias", "local", "return", "shift", "test",
    "[", "[[", "true", "false", "if", "for", "while", "until", "case",
];
/// What a first word starts with when it opens a subshell or a group.
const SHELL_OPENERS: [char; 2] = ['(', '{'];

/// What a project tells the factory about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactoryConfig {
    /// The main checkout this configuration belongs to. Two repositories
    /// with the same directory name would otherwise share a project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub base_branch: String,
    /// Where task worktrees go. Defaults to `~/.factory/<project>/worktrees`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktrees_dir: Option<String>,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub planning: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub building: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub verification: PhaseConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub publishing: PhaseConfig,
    #[serde(default, skip_serializing_if = "Commands::is_empty")]
    pub commands: Commands,
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default, skip_serializing_if = "PhaseConfig::is_empty")]
    pub revise: PhaseConfig,
    #[serde(default, skip_serializing_if = "ReviewConfig::is_default")]
    pub review: ReviewConfig,
    #[serde(default, skip_serializing_if = "MergingConfig::is_default")]
    pub merging: MergingConfig,
}

impl FactoryConfig {
    pub fn initial(repository: &Path) -> Self {
        Self {
            repository: Some(repository.display().to_string()),
            base_branch: "main".to_string(),
            worktrees_dir: None,
            planning: PhaseConfig::default(),
            building: PhaseConfig::default(),
            verification: PhaseConfig::default(),
            publishing: PhaseConfig::default(),
            commands: Commands::default(),
            agent: AgentConfig::default(),
            revise: PhaseConfig::default(),
            review: ReviewConfig::default(),
            merging: MergingConfig::default(),
        }
    }

    /// Fails if this configuration belongs to another repository than
    /// `root`: projects are named after the repository's directory, so two
    /// repositories with the same name would share one home.
    pub fn ensure_belongs_to(&self, root: &Path, home: &Path) -> anyhow::Result<()> {
        let root = root.display().to_string();
        match &self.repository {
            Some(repository) if *repository != root => bail!(
                "{} belongs to the repository at {repository}, not to {root}; set \
                 FACTORY_HOME to keep this repository's tasks elsewhere",
                home.display()
            ),
            _ => Ok(()),
        }
    }

    /// Fails if this configuration cannot be the project's at `home` for
    /// the repository at `root`: the home is no project's, or the
    /// configuration is another repository's.
    pub fn ensure_project(&self, root: &Path, home: &Path) -> anyhow::Result<()> {
        Project::ensure_home(home)?;
        self.ensure_belongs_to(root, home)
    }

    /// The name of the playbook declared for the phase, if any.
    pub fn playbook_for(&self, phase: Phase) -> Option<&str> {
        self.phase_config(phase)?.playbook.as_deref()
    }

    /// Where the task's plan is, relative to its worktree, if the project
    /// declared where its plans go.
    pub fn plan_path(&self, slug: &TaskSlug) -> Option<String> {
        self.planning
            .plan
            .as_ref()
            .map(|plan| plan.replace(TASK, slug.as_str()))
    }

    /// The checks the project declared for the phase, which the factory
    /// runs before a task may leave it.
    pub fn declared_checks_for(&self, phase: Phase, slug: &TaskSlug) -> Vec<Check> {
        self.phase_config(phase)
            .into_iter()
            .flat_map(|config| &config.checks)
            .map(|(name, command)| Check::new(name, command).for_task(slug))
            .collect()
    }

    /// The build, the tests and the lint, where code may have changed
    /// (building, verification and revise).
    pub fn command_checks_for(&self, phase: Phase, slug: &TaskSlug) -> Vec<Check> {
        let commands = match phase {
            Phase::Building | Phase::Verification | Phase::Revise => self.command_checks(),
            _ => vec![],
        };
        commands
            .into_iter()
            .map(|check| check.for_task(slug))
            .collect()
    }

    /// What a phase's agent may use without asking: the tools the project
    /// allows, and the programs of the commands it declared, since the agent
    /// runs those to check its own work.
    pub fn allowed_tools(&self) -> Vec<String> {
        self.allowed_tools_from(&self.agent.allowed_tools)
    }

    /// The agent settings of the phase: its `agent` table over `[agent]`.
    /// A phase without a table of its own gets `[agent]`'s.
    pub fn agent_settings(&self, phase: Phase) -> AgentSettings {
        let own = self
            .phase_config(phase)
            .map(|config| config.agent.clone())
            .unwrap_or_default();
        AgentSettings {
            model: own.model.or_else(|| self.agent.model.clone()),
            effort: own.effort.or_else(|| self.agent.effort.clone()),
            timeout_minutes: own.timeout_minutes.unwrap_or(self.agent.timeout_minutes),
            allowed_tools: self.allowed_tools_from(
                own.allowed_tools
                    .as_deref()
                    .unwrap_or(&self.agent.allowed_tools),
            ),
            tools: own.tools.or_else(|| self.agent.tools.clone()),
            mcp_servers: own.mcp_servers.or_else(|| self.agent.mcp_servers.clone()),
        }
    }

    /// "`timeout_minutes` under [<table>] must be at least 1" for each
    /// zero timeout, `[agent]` first, then the phases in order.
    pub fn invalid_agent_values(&self) -> Vec<String> {
        self.agent_tables()
            .into_iter()
            .filter(|(_, agent)| agent.timeout_minutes == Some(0))
            .map(|(table, _)| format!("`timeout_minutes` under [{table}] must be at least 1"))
            .collect()
    }

    /// Every name of every `mcp_servers`, `[agent]` first, then the phases
    /// in order, each in the order written.
    pub fn declared_mcp_servers(&self) -> Vec<DeclaredMcpServer> {
        self.agent_tables()
            .into_iter()
            .flat_map(|(table, agent)| {
                agent
                    .mcp_servers
                    .unwrap_or_default()
                    .into_iter()
                    .map(move |name| DeclaredMcpServer {
                        name,
                        table: table.clone(),
                    })
            })
            .collect()
    }

    /// The program each declared check and command runs first, once per
    /// program, in written order, naming the first declaration that uses
    /// it. A shell builtin or keyword is no program.
    pub fn declared_programs(&self) -> Vec<DeclaredProgram> {
        self.declarations()
            .into_iter()
            .filter_map(|(used_by, command)| {
                program(&command)
                    .filter(|program| is_looked_up(program))
                    .map(|program| DeclaredProgram { program, used_by })
            })
            .fold(vec![], |mut programs, declared| {
                if !programs.iter().any(|seen| seen.program == declared.program) {
                    programs.push(declared);
                }
                programs
            })
    }

    /// `listed`, then the programs of every declared check and command,
    /// each tool once.
    fn allowed_tools_from(&self, listed: &[String]) -> Vec<String> {
        let declared = Phase::ALL
            .into_iter()
            .filter_map(|phase| self.phase_config(phase))
            .flat_map(|config| config.checks.values().cloned())
            .chain(self.command_checks().into_iter().map(|check| check.command));
        let programs = declared
            .filter_map(|command| program(&command))
            .map(|program| format!("Bash({program} *)"));
        listed
            .iter()
            .cloned()
            .chain(programs)
            .fold(vec![], |mut tools, tool| {
                if !tools.contains(&tool) {
                    tools.push(tool);
                }
                tools
            })
    }

    /// Every table of agent settings by its name: `[agent]`, as a phase's
    /// table that sets every key it has, then each phase's, in order.
    fn agent_tables(&self) -> Vec<(String, PhaseAgentConfig)> {
        let shared = PhaseAgentConfig {
            model: self.agent.model.clone(),
            effort: self.agent.effort.clone(),
            timeout_minutes: Some(self.agent.timeout_minutes),
            allowed_tools: Some(self.agent.allowed_tools.clone()),
            tools: self.agent.tools.clone(),
            mcp_servers: self.agent.mcp_servers.clone(),
        };
        let phases = Phase::ALL.into_iter().filter_map(|phase| {
            self.phase_config(phase)
                .map(|config| (format!("{phase}.agent"), config.agent.clone()))
        });
        [("agent".to_string(), shared)]
            .into_iter()
            .chain(phases)
            .collect()
    }

    fn phase_config(&self, phase: Phase) -> Option<&PhaseConfig> {
        match phase {
            Phase::Planning => Some(&self.planning),
            Phase::Building => Some(&self.building),
            Phase::Verification => Some(&self.verification),
            Phase::Publishing => Some(&self.publishing),
            Phase::Revise => Some(&self.revise),
            _ => None,
        }
    }

    /// Every declared check and command, in written order, each with where
    /// it is declared: the phases' checks, then the commands.
    fn declarations(&self) -> Vec<(String, String)> {
        let checks = Phase::ALL
            .into_iter()
            .filter_map(|phase| self.phase_config(phase).map(|config| (phase, config)))
            .flat_map(|(phase, config)| {
                config.checks.iter().map(move |(name, command)| {
                    (format!("the {phase} check '{name}'"), command.clone())
                })
            });
        let commands = self
            .command_checks()
            .into_iter()
            .map(|check| (format!("the {} command", check.name), check.command));
        checks.chain(commands).collect()
    }

    fn command_checks(&self) -> Vec<Check> {
        declared(&[
            ("build", &self.commands.build),
            ("test", &self.commands.test),
            ("lint", &self.commands.lint),
        ])
    }
}

/// The program a check command runs: its first word after one leading `!`
/// and any `NAME=value` words, split as the shell splits them, or on
/// whitespace when the quotes do not balance. A `!` anywhere else is no
/// program: allowing it would allow every negated command.
fn program(command: &str) -> Option<String> {
    let words = shell_words(command);
    let negated = words.first().is_some_and(|word| word == NEGATION);
    words
        .into_iter()
        .skip(usize::from(negated))
        .find(|word| !is_assignment(word))
        .filter(|word| word != NEGATION)
}

/// Whether a first word names a program the factory can look up: not one
/// the shell runs itself, nor one it expands into what the factory cannot
/// tell.
fn is_looked_up(program: &str) -> bool {
    !SHELL_BUILTINS.contains(&program)
        && !program.starts_with(SHELL_OPENERS)
        && !program.starts_with('~')
        && !program.contains('$')
}

fn shell_words(command: &str) -> Vec<String> {
    shlex::split(command).unwrap_or_else(|| command.split_whitespace().map(String::from).collect())
}

/// `NAME=value`, which the shell reads as a variable for the command.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn declared(commands: &[(&str, &Option<String>)]) -> Vec<Check> {
    commands
        .iter()
        .filter_map(|(name, command)| command.as_ref().map(|command| Check::new(name, command)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::some_config;

    #[test]
    fn it_should_belong_to_the_repository_it_names() {
        let config = FactoryConfig::initial(Path::new("/code/todo-cli"));

        assert_eq!(
            config
                .ensure_belongs_to(
                    Path::new("/code/todo-cli"),
                    Path::new("/home/me/.factory/todo-cli")
                )
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_belong_to_any_repository_if_it_names_none() {
        let config = FactoryConfig {
            repository: None,
            ..FactoryConfig::initial(Path::new("/code/todo-cli"))
        };

        assert_eq!(
            config
                .ensure_belongs_to(
                    Path::new("/code/other/todo-cli"),
                    Path::new("/home/me/.factory/todo-cli")
                )
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_fail_to_be_a_project_s_config_in_the_shared_playbooks_folder() {
        let config = FactoryConfig::initial(Path::new("/code/playbooks"));

        assert_eq!(
            config
                .ensure_project(
                    Path::new("/code/playbooks"),
                    Path::new("/home/me/.factory/playbooks")
                )
                .map_err(|error| error.to_string()),
            Err(
                "a repository named `playbooks` cannot be a project: /home/me/.factory/playbooks \
                 holds the shared playbooks; rename the repository's directory"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_be_the_config_of_the_project_of_its_repository() {
        let config = FactoryConfig::initial(Path::new("/code/todo-cli"));

        assert_eq!(
            config
                .ensure_project(
                    Path::new("/code/todo-cli"),
                    Path::new("/home/me/.factory/todo-cli")
                )
                .map_err(|error| error.to_string()),
            Ok(())
        );
    }

    #[test]
    fn it_should_fail_if_it_belongs_to_another_repository() {
        let config = FactoryConfig::initial(Path::new("/code/other/todo-cli"));

        assert_eq!(
            config
                .ensure_belongs_to(
                    Path::new("/code/todo-cli"),
                    Path::new("/home/me/.factory/todo-cli")
                )
                .map_err(|error| error.to_string()),
            Err(
                "/home/me/.factory/todo-cli belongs to the repository at /code/other/todo-cli, \
                 not to /code/todo-cli; set FACTORY_HOME to keep this repository's tasks \
                 elsewhere"
                    .to_string()
            )
        );
    }

    #[test]
    fn it_should_allow_the_program_after_a_negation_and_variable_assignments() {
        let config = config_with_checks(&[
            ("negated", "! one --flag"),
            ("underscored", "_X=1 two"),
            ("mixed", "A1_b=1 three"),
        ]);

        assert_eq!(
            config.allowed_tools(),
            vec!["Read", "Bash(one *)", "Bash(two *)", "Bash(three *)"]
        );
    }

    #[test]
    fn it_should_allow_words_that_are_not_variable_assignments_as_the_program() {
        let config = config_with_checks(&[
            ("digit first", "1X=1 one"),
            ("dash", "A-B=1 two"),
            ("no name", "=x three"),
        ]);

        assert_eq!(
            config.allowed_tools(),
            vec!["Read", "Bash(1X=1 *)", "Bash(A-B=1 *)", "Bash(=x *)"]
        );
    }

    #[test]
    fn it_should_allow_no_tool_for_a_negation_out_of_place() {
        let config = config_with_checks(&[("twice", "! ! grep x"), ("late", "FOO=1 ! grep x")]);

        assert_eq!(config.allowed_tools(), vec!["Read"]);
    }

    #[test]
    fn it_should_split_on_whitespace_a_command_whose_quotes_do_not_balance() {
        let config = config_with_checks(&[("unbalanced", "FOO=\"a cmd --flag")]);

        assert_eq!(config.allowed_tools(), vec!["Read", "Bash(cmd *)"]);
    }

    #[test]
    fn it_should_take_the_program_a_command_runs_first() {
        let config = FactoryConfig {
            commands: Commands {
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: None,
            },
            ..config_with_checks(&[("no todo", "! FOO=1 grep -r TODO src")])
        };

        assert_eq!(
            config.declared_programs(),
            vec![
                DeclaredProgram {
                    program: "grep".to_string(),
                    used_by: "the building check 'no todo'".to_string(),
                },
                DeclaredProgram {
                    program: "cargo".to_string(),
                    used_by: "the build command".to_string(),
                },
            ]
        );
    }

    #[test]
    fn it_should_not_look_up_shell_builtins() {
        let config = FactoryConfig {
            commands: Commands::default(),
            ..config_with_checks(&[("web tests", "cd web && npm test")])
        };

        assert_eq!(config.declared_programs(), vec![]);
    }

    #[test]
    fn it_should_not_look_up_shell_syntax() {
        let config = FactoryConfig {
            commands: Commands {
                lint: Some("(cd web && npm run lint)".to_string()),
                ..Commands::default()
            },
            ..config_with_checks(&[
                ("grouped", "{ cargo fmt --check; }"),
                ("placeholder", ": placeholder"),
                ("bash test", "[[ -f x ]]"),
                ("has jq", "command -v jq"),
                ("done", "exit 0"),
            ])
        };

        assert_eq!(config.declared_programs(), vec![]);
    }

    #[test]
    fn it_should_not_look_up_a_program_the_shell_expands() {
        let config = FactoryConfig {
            commands: Commands {
                lint: Some("~/bin/x run".to_string()),
                test: Some("$CARGO test".to_string()),
                ..Commands::default()
            },
            ..config_with_checks(&[("home tool", "$HOME/bin/x"), ("tools", "${TOOLS}/x")])
        };

        assert_eq!(config.declared_programs(), vec![]);
    }

    fn config_with_checks(checks: &[(&str, &str)]) -> FactoryConfig {
        FactoryConfig {
            building: checks
                .iter()
                .fold(PhaseConfig::default(), |phase, (name, command)| {
                    phase.with_check(name, command)
                }),
            commands: Commands::default(),
            agent: AgentConfig {
                allowed_tools: vec!["Read".to_string()],
                ..AgentConfig::default()
            },
            ..some_config()
        }
    }
}
