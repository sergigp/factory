use std::fs;
use std::path::Path;

use anyhow::{Context, bail};

use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::task::phase::Phase;
use crate::infrastructure::shared::factory_paths::{FactoryPaths, PLAYBOOKS_DIR};

const PLAYBOOKS_HINT: &str = "\n# Per phase: the playbook its agent follows, <name> for\n# ~/.factory/playbooks/<name>.md or <set>/<name> for\n# ~/.factory/playbooks/<set>/<name>.md (the project is not ready while any phase\n# has none), and\n# commands the factory runs itself, in the order written, before the task may leave\n# the phase. {task} stands for the task's slug.\n# [planning]\n# playbook = \"...\"\n# checks = { \"plan validates\" = \"...\" }\n# [building]\n# playbook = \"...\"\n# [verification]\n# playbook = \"...\"\n# [publishing]\n# playbook = \"...\"\n# [revise]\n# playbook = \"...\"\n";
const REVIEW_HINT: &str = "\n# How the factory watches a task's pull request, decides whether it merges alone\n# (auto_merge: never, low, medium or high, the highest complexity that may), and merges it.\n# [review]\n# auto_merge = \"never\"\n# human_paths = [\"migrations/**\"]\n# human_checks = { \"coverage kept\" = \"...\" }\n# bots = [\"coderabbit\"]\n# max_rounds = 3\n# poll_secs = 60\n# [merging]\n# method = \"squash\"\n";
const COMMANDS_HINT: &str = "\n# Commands the factory runs itself to check a task's gates, in the task's worktree.\n# [commands]\n# build = \"cargo build\"\n# test = \"cargo test\"\n# lint = \"cargo clippy -- -D warnings\"\n";

pub trait ConfigRepository: Send + Sync {
    fn find(&self) -> anyhow::Result<Option<FactoryConfig>>;
    fn save(&self, config: &FactoryConfig) -> anyhow::Result<()>;
}

/// Stores the configuration as `config.toml` in the project's home, the
/// only place it is read from.
pub struct TomlConfigRepository {
    paths: FactoryPaths,
}

impl TomlConfigRepository {
    pub fn new(paths: FactoryPaths) -> Self {
        Self { paths }
    }
}

impl ConfigRepository for TomlConfigRepository {
    fn find(&self) -> anyhow::Result<Option<FactoryConfig>> {
        self.ensure_not_playbooks()?;
        let config = self.read(&self.paths.config_file())?;
        self.ensure_same_repository(config.as_ref())?;
        Ok(config)
    }

    fn save(&self, config: &FactoryConfig) -> anyhow::Result<()> {
        let dir = self.paths.home();
        fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
        let content = toml::to_string_pretty(config).context("could not serialise config")?;
        fs::write(
            self.paths.config_file(),
            format!("{content}{}", hints(config)),
        )
        .with_context(|| format!("could not write {}", self.paths.config_file().display()))
    }
}

/// Commented examples of the tables the user has not declared yet.
fn hints(config: &FactoryConfig) -> String {
    let playbooks = Phase::ALL
        .into_iter()
        .all(|phase| config.playbook_for(phase).is_none());
    let review = config.review.is_default() && config.merging.is_default();
    [
        (playbooks, PLAYBOOKS_HINT),
        (review, REVIEW_HINT),
        (config.commands.is_empty(), COMMANDS_HINT),
    ]
    .into_iter()
    .filter_map(|(missing, hint)| missing.then_some(hint))
    .collect()
}

impl TomlConfigRepository {
    fn read(&self, path: &Path) -> anyhow::Result<Option<FactoryConfig>> {
        if !path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(path)
            .with_context(|| format!("could not read {}", path.display()))?;
        toml::from_str(&content)
            .map(Some)
            .with_context(|| format!("could not parse {}", path.display()))
    }

    /// A project's home is named after its repository's directory, so one
    /// named `playbooks` would be the shared playbooks folder.
    fn ensure_not_playbooks(&self) -> anyhow::Result<()> {
        let home = self.paths.home();
        if home.file_name().is_some_and(|name| name == PLAYBOOKS_DIR) {
            bail!(
                "a repository named `{PLAYBOOKS_DIR}` cannot be a project: {} holds the shared \
                 playbooks; rename the repository's directory",
                home.display()
            );
        }
        Ok(())
    }

    /// Projects are named after the repository's directory, so two
    /// repositories with the same name would share one home.
    fn ensure_same_repository(&self, own: Option<&FactoryConfig>) -> anyhow::Result<()> {
        let root = self.paths.root().display().to_string();
        match own.and_then(|config| config.repository.as_ref()) {
            Some(repository) if *repository != root => bail!(
                "{} belongs to the repository at {repository}, not to {root}; set \
                 FACTORY_HOME to keep this repository's tasks elsewhere",
                self.paths.home().display()
            ),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::auto_merge::AutoMerge;
    use crate::domain::config::commands::Commands;
    use crate::domain::config::human_path::HumanPath;
    use crate::domain::config::merging_config::MergingConfig;
    use crate::domain::config::phase_config::PhaseConfig;
    use crate::domain::config::review_config::ReviewConfig;
    use crate::domain::pull_request::merge_method::MergeMethod;
    use crate::infrastructure::shared::factory_paths::TestFactoryDir;
    use crate::test_support::commit_config;

    #[test]
    fn it_should_read_inline_table_checks_in_the_order_written() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        fs::create_dir_all(dir.paths().home()).unwrap();
        fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n[building]\n\
             checks = { zeta = \"echo zeta\", alpha = \"echo alpha\" }\n",
        )
        .unwrap();

        let checks: Option<Vec<(String, String)>> = repository
            .find()
            .unwrap()
            .map(|config| config.building.checks.into_iter().collect());

        assert_eq!(
            checks,
            Some(vec![
                ("zeta".to_string(), "echo zeta".to_string()),
                ("alpha".to_string(), "echo alpha".to_string()),
            ])
        );
    }

    #[test]
    fn it_should_find_a_saved_config() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        let config = FactoryConfig {
            repository: None,
            base_branch: "trunk".to_string(),
            worktrees_dir: Some("~/.herdr/worktrees/todo-cli".to_string()),
            planning: PhaseConfig::with_playbook("openspec-plan")
                .with_check("plan validates", "openspec validate {task} --type change"),
            building: PhaseConfig::default().with_check("tasks done", "scripts/tasks-done {task}"),
            verification: PhaseConfig::with_playbook("rust-audit"),
            commands: Commands {
                build: Some("cargo build".to_string()),
                test: Some("cargo test".to_string()),
                lint: None,
            },
            ..FactoryConfig::initial(Path::new("/code/todo-cli"))
        };

        repository.save(&config).unwrap();

        assert_eq!(repository.find().unwrap(), Some(config));
    }

    #[test]
    fn it_should_find_a_saved_config_without_commands() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&initial(&dir)).unwrap();

        assert_eq!(repository.find().unwrap(), Some(initial(&dir)));
    }

    #[test]
    fn it_should_leave_the_commands_table_for_the_user_to_declare() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&initial(&dir)).unwrap();

        assert_eq!(
            fs::read_to_string(dir.paths().config_file()).unwrap(),
            format!(
                "repository = \"{}\"\nbase_branch = \"main\"\n\n[agent]\ncommand = \"claude\"\n\
                 timeout_minutes = 60\nallowed_tools = [\n    \"Read\",\n    \"Edit\",\n    \
                 \"Write\",\n    \"Glob\",\n    \"Grep\",\n    \"Bash(git *)\",\n    \
                 \"Bash(gh *)\",\n    \"Bash(factory *)\",\n    \"Bash(openspec *)\",\n]\n\
                 {PLAYBOOKS_HINT}{REVIEW_HINT}{COMMANDS_HINT}",
                dir.paths().root().display()
            )
        );
    }

    #[test]
    fn it_should_hint_both_playbook_name_forms() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&initial(&dir)).unwrap();

        let saved = fs::read_to_string(dir.paths().config_file()).unwrap();
        let hint: Vec<&str> = saved
            .lines()
            .skip_while(|line| !line.starts_with("# Per phase"))
            .take(4)
            .collect();
        assert_eq!(
            hint,
            vec![
                "# Per phase: the playbook its agent follows, <name> for",
                "# ~/.factory/playbooks/<name>.md or <set>/<name> for",
                "# ~/.factory/playbooks/<set>/<name>.md (the project is not ready while any phase",
                "# has none), and",
            ]
        );
    }

    #[test]
    fn it_should_read_the_review_and_merging_tables() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        fs::create_dir_all(dir.paths().home()).unwrap();
        fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n\
             [revise]\nplaybook = \"pr-revise\"\n\
             [review]\nauto_merge = \"medium\"\nhuman_paths = [\"migrations/**\"]\n\
             human_checks = { coverage = \"scripts/coverage-kept\" }\nbots = [\"coderabbit\"]\n\
             max_rounds = 5\npoll_secs = 30\n\
             [merging]\nmethod = \"rebase\"\n",
        )
        .unwrap();

        let config = repository.find().unwrap().unwrap();

        assert_eq!(
            (config.revise, config.review, config.merging),
            (
                PhaseConfig::with_playbook("pr-revise"),
                ReviewConfig {
                    auto_merge: AutoMerge::Medium,
                    human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                    human_checks: [("coverage".to_string(), "scripts/coverage-kept".to_string())]
                        .into_iter()
                        .collect(),
                    bots: vec!["coderabbit".to_string()],
                    max_rounds: 5,
                    poll_secs: 30,
                },
                MergingConfig {
                    method: Some(MergeMethod::Rebase),
                },
            )
        );
    }

    #[test]
    fn it_should_default_the_rounds_and_poll_of_a_review_table_that_leaves_them_out() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        fs::create_dir_all(dir.paths().home()).unwrap();
        fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n[review]\nauto_merge = \"low\"\n",
        )
        .unwrap();

        let config = repository.find().unwrap().map(|config| config.review);

        assert_eq!(
            config,
            Some(ReviewConfig {
                auto_merge: AutoMerge::Low,
                human_paths: vec![],
                human_checks: Default::default(),
                bots: vec![],
                max_rounds: 3,
                poll_secs: 60,
            })
        );
    }

    #[test]
    fn it_should_leave_no_review_hint_if_the_review_or_merging_table_is_declared() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        let declared = [
            FactoryConfig {
                review: ReviewConfig {
                    auto_merge: AutoMerge::Low,
                    ..ReviewConfig::default()
                },
                ..initial(&dir)
            },
            FactoryConfig {
                merging: MergingConfig {
                    method: Some(MergeMethod::Rebase),
                },
                ..initial(&dir)
            },
        ];

        let hinted = declared.map(|config| {
            repository.save(&config).unwrap();
            fs::read_to_string(dir.paths().config_file())
                .unwrap()
                .contains(REVIEW_HINT)
        });

        assert_eq!(hinted, [false, false]);
    }

    #[test]
    fn it_should_refuse_an_unknown_auto_merge() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        fs::create_dir_all(dir.paths().home()).unwrap();
        fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n[review]\nauto_merge = \"sometimes\"\n",
        )
        .unwrap();

        let refused = repository
            .find()
            .map_err(|problem| format!("{problem:#}"))
            .map_err(|problem| problem.contains("unknown variant `sometimes`"));

        assert_eq!(refused, Err(true));
    }

    #[test]
    fn it_should_refuse_an_invalid_human_paths_glob() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        fs::create_dir_all(dir.paths().home()).unwrap();
        fs::write(
            dir.paths().config_file(),
            "base_branch = \"main\"\n[review]\nhuman_paths = [\"**.sql\"]\n",
        )
        .unwrap();

        let refused = repository
            .find()
            .map_err(|problem| format!("{problem:#}"))
            .map_err(|problem| {
                (
                    problem.contains("config.toml"),
                    problem.contains("invalid human_paths glob '**.sql'"),
                )
            });

        assert_eq!(refused, Err((true, true)));
    }

    #[test]
    fn it_should_hint_revise_review_and_merging_in_a_fresh_config() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        repository.save(&initial(&dir)).unwrap();

        let saved = fs::read_to_string(dir.paths().config_file()).unwrap();
        let hinted = [
            "# [revise]",
            "# [review]",
            "# auto_merge = \"never\"",
            "# human_paths = [\"migrations/**\"]",
            "# human_checks = { \"coverage kept\" = \"...\" }",
            "# bots = [\"coderabbit\"]",
            "# max_rounds = 3",
            "# poll_secs = 60",
            "# [merging]",
            "# method = \"squash\"",
        ]
        .map(|line| saved.lines().any(|written| written == line));
        assert_eq!(hinted, [true; 10]);
    }

    #[test]
    fn it_should_leave_no_hint_for_a_table_the_user_declared() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        let declared = FactoryConfig {
            building: PhaseConfig::with_playbook("rust-build"),
            commands: Commands {
                build: None,
                test: Some("cargo test".to_string()),
                lint: None,
            },
            ..initial(&dir)
        };

        repository.save(&declared).unwrap();

        let saved = fs::read_to_string(dir.paths().config_file()).unwrap();
        assert_eq!(
            (
                saved.contains(PLAYBOOKS_HINT),
                saved.contains(COMMANDS_HINT)
            ),
            (false, false)
        );
    }

    #[test]
    fn it_should_fail_if_the_project_home_belongs_to_another_repository() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        repository
            .save(&FactoryConfig::initial(Path::new("/code/other/todo-cli")))
            .unwrap();

        assert_eq!(
            repository.find().map_err(|error| error.to_string()),
            Err(format!(
                "{} belongs to the repository at /code/other/todo-cli, not to {}; set \
                 FACTORY_HOME to keep this repository's tasks elsewhere",
                dir.paths().home().display(),
                dir.paths().root().display()
            ))
        );
    }

    #[test]
    fn it_should_not_read_a_config_committed_in_the_repository() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());
        commit_config(&dir, "base_branch = \"trunk\"\n");

        assert_eq!(repository.find().unwrap(), None);
    }

    #[test]
    fn it_should_find_nothing_if_not_initialised() {
        let dir = TestFactoryDir::new();
        let repository = TomlConfigRepository::new(dir.paths());

        assert_eq!(repository.find().unwrap(), None);
    }

    #[test]
    fn it_should_fail_to_find_the_config_of_a_repository_named_playbooks() {
        let repository = TomlConfigRepository::new(FactoryPaths::in_home(
            "/code/playbooks",
            "/home/me/.factory",
        ));

        assert_eq!(
            repository.find().map_err(|error| error.to_string()),
            Err(
                "a repository named `playbooks` cannot be a project: /home/me/.factory/playbooks \
                 holds the shared playbooks; rename the repository's directory"
                    .to_string()
            )
        );
    }

    fn initial(dir: &TestFactoryDir) -> FactoryConfig {
        FactoryConfig::initial(dir.paths().root())
    }
}
