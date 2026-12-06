use indexmap::IndexMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::phase_agent_view::PhaseAgentView;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::phase::Phase;

/// The configuration in effect, so an agent never has to know where it is
/// stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigView {
    pub base_branch: String,
    /// Where a task's plan goes, relative to its worktree.
    pub plan: Option<String>,
    pub planning_playbook: Option<String>,
    pub building_playbook: Option<String>,
    pub verification_playbook: Option<String>,
    pub publishing_playbook: Option<String>,
    /// The commands declared for each phase's gate, by name. The build, test
    /// and lint commands below are added to building and verification.
    pub planning_checks: IndexMap<String, String>,
    pub building_checks: IndexMap<String, String>,
    pub verification_checks: IndexMap<String, String>,
    pub publishing_checks: IndexMap<String, String>,
    pub build: Option<String>,
    pub test: Option<String>,
    pub lint: Option<String>,
    /// The program that runs the agent of a phase.
    pub agent_command: String,
    pub agent_model: Option<String>,
    pub agent_timeout_minutes: u64,
    /// What a phase's agent may use without asking: the tools the project
    /// allows, and the programs of the commands it declared.
    pub agent_allowed_tools: Vec<String>,
    /// Each agent phase's settings, by phase name, in phase order.
    pub phase_agents: IndexMap<String, PhaseAgentView>,
    pub revise_playbook: Option<String>,
    pub revise_checks: IndexMap<String, String>,
    /// The highest complexity that merges alone, or `never`.
    pub auto_merge: String,
    pub human_paths: Vec<String>,
    pub human_checks: IndexMap<String, String>,
    pub bots: Vec<String>,
    pub max_rounds: u32,
    pub poll_secs: u64,
    /// None: the first method the repository allows.
    pub merge_method: Option<String>,
}

impl From<FactoryConfig> for ConfigView {
    fn from(config: FactoryConfig) -> Self {
        let agent_allowed_tools = config.allowed_tools();
        let phase_agents = Phase::ALL
            .into_iter()
            .filter(|phase| phase.has_playbook())
            .map(|phase| {
                let settings = config.agent_settings(phase);
                (phase.to_string(), PhaseAgentView::from(settings))
            })
            .collect();
        Self {
            revise_playbook: config.revise.playbook,
            revise_checks: config.revise.checks,
            auto_merge: config.review.auto_merge.as_str().to_string(),
            human_paths: config
                .review
                .human_paths
                .iter()
                .map(|path| path.as_str().to_string())
                .collect(),
            human_checks: config.review.human_checks,
            bots: config.review.bots,
            max_rounds: config.review.max_rounds,
            poll_secs: config.review.poll_secs,
            merge_method: config
                .merging
                .method
                .map(|method| method.as_str().to_string()),
            agent_allowed_tools,
            phase_agents,
            agent_command: config.agent.command,
            agent_model: config.agent.model,
            agent_timeout_minutes: config.agent.timeout_minutes,
            base_branch: config.base_branch,
            plan: config.planning.plan,
            planning_playbook: config.planning.playbook,
            building_playbook: config.building.playbook,
            verification_playbook: config.verification.playbook,
            publishing_playbook: config.publishing.playbook,
            planning_checks: config.planning.checks,
            building_checks: config.building.checks,
            verification_checks: config.verification.checks,
            publishing_checks: config.publishing.checks,
            build: config.commands.build,
            test: config.commands.test,
            lint: config.commands.lint,
        }
    }
}

impl fmt::Display for ConfigView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let declared = |value: &Option<String>| value.clone().unwrap_or("(not declared)".into());
        writeln!(f, "base branch:           {}", self.base_branch)?;
        writeln!(f, "plan:                  {}", declared(&self.plan))?;
        writeln!(
            f,
            "planning playbook:     {}",
            declared(&self.planning_playbook)
        )?;
        writeln!(
            f,
            "building playbook:     {}",
            declared(&self.building_playbook)
        )?;
        writeln!(
            f,
            "verification playbook: {}",
            declared(&self.verification_playbook)
        )?;
        writeln!(
            f,
            "publishing playbook:   {}",
            declared(&self.publishing_playbook)
        )?;
        writeln!(
            f,
            "revise playbook:       {}",
            declared(&self.revise_playbook)
        )?;
        [
            ("planning", &self.planning_checks),
            ("building", &self.building_checks),
            ("verification", &self.verification_checks),
            ("publishing", &self.publishing_checks),
            ("revise", &self.revise_checks),
        ]
        .into_iter()
        .flat_map(|(phase, checks)| checks.iter().map(move |check| (phase, check)))
        .try_for_each(|(phase, (name, command))| {
            writeln!(f, "{phase} check:  {name}: {command}")
        })?;
        writeln!(f, "build:                 {}", declared(&self.build))?;
        writeln!(f, "test:                  {}", declared(&self.test))?;
        writeln!(f, "lint:                  {}", declared(&self.lint))?;
        writeln!(f, "auto merge:            {}", self.auto_merge)?;
        if !self.human_paths.is_empty() {
            writeln!(f, "human paths:           {}", self.human_paths.join(", "))?;
        }
        self.human_checks
            .iter()
            .try_for_each(|(name, command)| writeln!(f, "human check:  {name}: {command}"))?;
        if !self.bots.is_empty() {
            writeln!(f, "bots:                  {}", self.bots.join(", "))?;
        }
        writeln!(f, "max rounds:            {}", self.max_rounds)?;
        writeln!(f, "poll:                  {} seconds", self.poll_secs)?;
        writeln!(
            f,
            "merge method:          {}",
            self.merge_method
                .clone()
                .unwrap_or("(the repository's first)".into())
        )?;
        writeln!(f, "agent command:         {}", self.agent_command)?;
        if let Some(model) = &self.agent_model {
            writeln!(f, "agent model:           {model}")?;
        }
        writeln!(
            f,
            "agent timeout:         {} minutes",
            self.agent_timeout_minutes
        )?;
        writeln!(
            f,
            "agent may use:         {}",
            self.agent_allowed_tools.join(", ")
        )?;
        self.phase_agents.iter().try_for_each(|(phase, agent)| {
            writeln!(f, "{:<23}{agent}", format!("{phase} agent:"))?;
            writeln!(
                f,
                "{:<23}{}",
                format!("{phase} may use:"),
                agent.allowed_tools.join(", ")
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_show_everything_a_project_declares() {
        let view = ConfigView {
            plan: Some("openspec/changes/{task}".to_string()),
            planning_playbook: Some("planning".to_string()),
            building_playbook: Some("building".to_string()),
            verification_playbook: Some("verification".to_string()),
            publishing_playbook: Some("publishing".to_string()),
            planning_checks: checks(&[("plan validates", "openspec validate {task}")]),
            building_checks: checks(&[("tasks done", "scripts/tasks-done {task}")]),
            verification_checks: checks(&[("no todos", "! grep -r TODO src")]),
            publishing_checks: checks(&[("ci green", "gh pr checks {task}"), ("a", "true")]),
            build: Some("cargo build".to_string()),
            test: Some("cargo test".to_string()),
            lint: Some("cargo clippy".to_string()),
            agent_model: Some("opus".to_string()),
            revise_playbook: Some("revise".to_string()),
            revise_checks: checks(&[("ci green", "gh pr checks {task}")]),
            auto_merge: "low".to_string(),
            human_paths: vec!["migrations/**".to_string(), "infra/**".to_string()],
            human_checks: checks(&[("coverage", "scripts/coverage-kept")]),
            bots: vec!["renovate".to_string()],
            max_rounds: 5,
            poll_secs: 30,
            merge_method: Some("squash".to_string()),
            ..undeclared()
        };

        assert_eq!(
            view.to_string(),
            "base branch:           main\n\
             plan:                  openspec/changes/{task}\n\
             planning playbook:     planning\n\
             building playbook:     building\n\
             verification playbook: verification\n\
             publishing playbook:   publishing\n\
             revise playbook:       revise\n\
             planning check:  plan validates: openspec validate {task}\n\
             building check:  tasks done: scripts/tasks-done {task}\n\
             verification check:  no todos: ! grep -r TODO src\n\
             publishing check:  ci green: gh pr checks {task}\n\
             publishing check:  a: true\n\
             revise check:  ci green: gh pr checks {task}\n\
             build:                 cargo build\n\
             test:                  cargo test\n\
             lint:                  cargo clippy\n\
             auto merge:            low\n\
             human paths:           migrations/**, infra/**\n\
             human check:  coverage: scripts/coverage-kept\n\
             bots:                  renovate\n\
             max rounds:            5\n\
             poll:                  30 seconds\n\
             merge method:          squash\n\
             agent command:         claude\n\
             agent model:           opus\n\
             agent timeout:         60 minutes\n\
             agent may use:         Read, Bash(cargo *)\n\
             planning agent:        default model, 60 minutes\n\
             planning may use:      Read, Bash(cargo *)\n\
             building agent:        default model, 60 minutes\n\
             building may use:      Read, Bash(cargo *)\n\
             verification agent:    default model, 60 minutes\n\
             verification may use:  Read, Bash(cargo *)\n\
             publishing agent:      default model, 60 minutes\n\
             publishing may use:    Read, Bash(cargo *)\n"
        );
    }

    #[test]
    fn it_should_show_each_phases_agent_in_the_text_form() {
        let shared = PhaseAgentView {
            allowed_tools: vec!["Read".to_string()],
            ..default_agent()
        };
        let view = ConfigView {
            agent_allowed_tools: vec!["Read".to_string()],
            phase_agents: IndexMap::from([
                ("planning".to_string(), shared.clone()),
                (
                    "building".to_string(),
                    PhaseAgentView {
                        model: Some("sonnet".to_string()),
                        effort: Some("medium".to_string()),
                        timeout_minutes: 90,
                        tools: Some(vec!["Read".to_string(), "Bash".to_string()]),
                        mcp_servers: Some(vec![]),
                        ..shared.clone()
                    },
                ),
                (
                    "verification".to_string(),
                    PhaseAgentView {
                        tools: Some(vec![]),
                        mcp_servers: Some(vec!["playwright".to_string(), "docs".to_string()]),
                        ..shared.clone()
                    },
                ),
                ("publishing".to_string(), shared),
            ]),
            ..undeclared()
        };

        assert_eq!(
            view.to_string(),
            "base branch:           main\n\
             plan:                  (not declared)\n\
             planning playbook:     (not declared)\n\
             building playbook:     (not declared)\n\
             verification playbook: (not declared)\n\
             publishing playbook:   (not declared)\n\
             revise playbook:       (not declared)\n\
             build:                 (not declared)\n\
             test:                  (not declared)\n\
             lint:                  (not declared)\n\
             auto merge:            never\n\
             max rounds:            3\n\
             poll:                  60 seconds\n\
             merge method:          (the repository's first)\n\
             agent command:         claude\n\
             agent timeout:         60 minutes\n\
             agent may use:         Read\n\
             planning agent:        default model, 60 minutes\n\
             planning may use:      Read\n\
             building agent:        sonnet, 90 minutes, effort medium, tools Read, Bash, mcp \
             servers (none)\n\
             building may use:      Read\n\
             verification agent:    default model, 60 minutes, tools (none), mcp servers \
             playwright, docs\n\
             verification may use:  Read\n\
             publishing agent:      default model, 60 minutes\n\
             publishing may use:    Read\n"
        );
    }

    #[test]
    fn it_should_say_what_a_project_does_not_declare() {
        let view = ConfigView {
            agent_allowed_tools: vec![],
            phase_agents: every_phase(PhaseAgentView {
                allowed_tools: vec![],
                ..default_agent()
            }),
            ..undeclared()
        };

        assert_eq!(
            view.to_string(),
            "base branch:           main\n\
             plan:                  (not declared)\n\
             planning playbook:     (not declared)\n\
             building playbook:     (not declared)\n\
             verification playbook: (not declared)\n\
             publishing playbook:   (not declared)\n\
             revise playbook:       (not declared)\n\
             build:                 (not declared)\n\
             test:                  (not declared)\n\
             lint:                  (not declared)\n\
             auto merge:            never\n\
             max rounds:            3\n\
             poll:                  60 seconds\n\
             merge method:          (the repository's first)\n\
             agent command:         claude\n\
             agent timeout:         60 minutes\n\
             agent may use:         \n\
             planning agent:        default model, 60 minutes\n\
             planning may use:      \n\
             building agent:        default model, 60 minutes\n\
             building may use:      \n\
             verification agent:    default model, 60 minutes\n\
             verification may use:  \n\
             publishing agent:      default model, 60 minutes\n\
             publishing may use:    \n"
        );
    }

    fn undeclared() -> ConfigView {
        ConfigView {
            base_branch: "main".to_string(),
            plan: None,
            planning_playbook: None,
            building_playbook: None,
            verification_playbook: None,
            publishing_playbook: None,
            planning_checks: IndexMap::new(),
            building_checks: IndexMap::new(),
            verification_checks: IndexMap::new(),
            publishing_checks: IndexMap::new(),
            build: None,
            test: None,
            lint: None,
            agent_command: "claude".to_string(),
            agent_model: None,
            agent_timeout_minutes: 60,
            agent_allowed_tools: vec!["Read".to_string(), "Bash(cargo *)".to_string()],
            phase_agents: every_phase(default_agent()),
            revise_playbook: None,
            revise_checks: IndexMap::new(),
            auto_merge: "never".to_string(),
            human_paths: vec![],
            human_checks: IndexMap::new(),
            bots: vec![],
            max_rounds: 3,
            poll_secs: 60,
            merge_method: None,
        }
    }

    /// The agent settings of a phase with no table of its own, under an
    /// `[agent]` that sets nothing.
    fn default_agent() -> PhaseAgentView {
        PhaseAgentView {
            model: None,
            effort: None,
            timeout_minutes: 60,
            allowed_tools: vec!["Read".to_string(), "Bash(cargo *)".to_string()],
            tools: None,
            mcp_servers: None,
        }
    }

    fn every_phase(agent: PhaseAgentView) -> IndexMap<String, PhaseAgentView> {
        ["planning", "building", "verification", "publishing"]
            .map(|phase| (phase.to_string(), agent.clone()))
            .into_iter()
            .collect()
    }

    fn checks(declared: &[(&str, &str)]) -> IndexMap<String, String> {
        declared
            .iter()
            .map(|(name, command)| (name.to_string(), command.to_string()))
            .collect()
    }
}
