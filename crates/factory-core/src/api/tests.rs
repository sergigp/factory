//! Every command and query, through the API, over real files in a temp
//! directory. The rules themselves are tested through the command line,
//! which sends the same commands and queries.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use super::Api;
use super::command::{
    Command, CommentOutcomeInput, FindingDecision, FindingInput, QuestionAnswer, QuestionInput,
    RiskInput,
};
use super::error::ApiError;
use super::project_selector::ProjectSelector;
use super::query::Query;
use super::reply::Reply;
use crate::domain::agent::agent_exit::AgentExit;
use crate::domain::agent::agent_session::AgentSession;
use crate::domain::agent::mcp_server::McpServer;
use crate::domain::agent::phase_run::PhaseRun;
use crate::domain::agent::silent_observer::SilentObserver;
use crate::domain::agent::task_run::TaskRun;
use crate::domain::attachment::attachment::Attachment;
use crate::domain::attachment::attachment_name::AttachmentName;
use crate::domain::attachment::image_bytes::ImageBytes;
use crate::domain::attachment::media_type::MediaType;
use crate::domain::config::agent_config::AgentConfig;
use crate::domain::config::auto_merge::AutoMerge;
use crate::domain::config::factory_config::FactoryConfig;
use crate::domain::config::human_path::HumanPath;
use crate::domain::config::merging_config::MergingConfig;
use crate::domain::config::phase_agent_config::PhaseAgentConfig;
use crate::domain::config::phase_config::PhaseConfig;
use crate::domain::config::review_config::ReviewConfig;
use crate::domain::finding::finding::Finding;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::finding_status::FindingStatus;
use crate::domain::finding::severity::Severity;
use crate::domain::pull_request::check_result::CheckResult;
use crate::domain::pull_request::checks_state::ChecksState;
use crate::domain::pull_request::ci_check::CiCheck;
use crate::domain::pull_request::merge_method::MergeMethod;
use crate::domain::pull_request::mergeability::Mergeability;
use crate::domain::pull_request::pull_request::PullRequest;
use crate::domain::pull_request::pull_request_review::PullRequestReview;
use crate::domain::pull_request::pull_request_state::PullRequestState;
use crate::domain::pull_request::pull_request_status::PullRequestStatus;
use crate::domain::pull_request::review_decision::ReviewDecision;
use crate::domain::pull_request::review_decision_kind::ReviewDecisionKind;
use crate::domain::pull_request::review_state::ReviewState;
use crate::domain::question::question::Question;
use crate::domain::question::question_id::QuestionId;
use crate::domain::question::question_status::QuestionStatus;
use crate::domain::review_comment::comment_author::CommentAuthor;
use crate::domain::review_comment::comment_id::CommentId;
use crate::domain::review_comment::comment_outcome::CommentOutcome;
use crate::domain::review_comment::comment_outcome_kind::CommentOutcomeKind;
use crate::domain::review_comment::review_comment::ReviewComment;
use crate::domain::services::outcome_reporter::OutcomeReporterApi;
use crate::domain::services::task_runner::TaskRunnerApi;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::complexity::Complexity;
use crate::domain::task::history_details::HistoryDetails;
use crate::domain::task::history_entry::HistoryEntry;
use crate::domain::task::outcome::Outcome;
use crate::domain::task::phase::Phase;
use crate::domain::task::phase_usage::PhaseUsage;
use crate::domain::task::report::Report;
use crate::domain::task::reported_risk::ReportedRisk;
use crate::domain::task::review_wait::ReviewWait;
use crate::domain::task::revise_reason::ReviseReason;
use crate::domain::task::risk_report::RiskReport;
use crate::domain::task::route::Route;
use crate::domain::task::route_basis::RouteBasis;
use crate::domain::task::route_kind::RouteKind;
use crate::domain::task::route_reason::RouteReason;
use crate::domain::task::stall_exit::StallExit;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_summary::TaskSummary;
use crate::domain::task::task_title::TaskTitle;
use crate::domain::task::task_usage::TaskUsage;
use crate::domain::task::waiting_for::WaitingFor;
use crate::domain::task::waiting_on::WaitingOn;
use crate::domain::task_log::session_start::SessionStart;
use crate::domain::task_log::task_log_entry::TaskLogEntry;
use crate::domain::task_log::task_log_event::TaskLogEvent;
use crate::domain::worktree::branch_changes::BranchChanges;
use crate::domain::worktree::worktree::{MISSING_WORKTREE, Worktree};
use crate::infrastructure::repositories::claude_agent_runner::{
    AgentRunner, AgentScript, InMemoryAgentRunner,
};
use crate::infrastructure::repositories::claude_app_agent::InMemoryAppAgent;
use crate::infrastructure::repositories::claude_mcp_server_repository::{
    FakeMcpServerRepository, McpServerRepository,
};
use crate::infrastructure::repositories::file_attachment_repository::{
    AttachmentRepository, FileAttachmentRepository,
};
use crate::infrastructure::repositories::file_comment_repository::{
    CommentRepository, FileCommentRepository,
};
use crate::infrastructure::repositories::file_finding_repository::FindingRepository;
use crate::infrastructure::repositories::file_question_repository::QuestionRepository;
use crate::infrastructure::repositories::file_task_log_repository::TaskLogRepository;
use crate::infrastructure::repositories::file_task_repository::{
    FileTaskRepository, TaskRepository,
};
use crate::infrastructure::repositories::git_worktree_repository::{
    FAKE_HEAD, InMemoryWorktreeRepository,
};
use crate::infrastructure::repositories::github_pull_request_repository::FakePullRequestRepository;
use crate::infrastructure::repositories::path_program_finder::FakeProgramFinder;
use crate::infrastructure::repositories::shell_check_runner::FakeCheckRunner;
use crate::infrastructure::repositories::toml_config_repository::{
    ConfigRepository, TomlConfigRepository,
};
use crate::infrastructure::shared::agent_supervisor::{InMemoryAgentSupervisor, SupervisedTask};
use crate::infrastructure::shared::clock::FixedClock;
use crate::infrastructure::shared::clock::MovingClock;
use crate::infrastructure::shared::factory_paths::{FactoryPaths, TestFactoryDir};
use crate::infrastructure::shared::task_lock::{TaskLockRepository, TaskLocks};
use crate::test_support::{
    REVIEW_HEAD, SLUG, after, attachment_repository, clock, config_repository, detailed, ended,
    finding, finding_repository, idle, initialise_project, now, outcome_reporter, playbook,
    playbook_repository, playbooks_for_every_phase, question, question_repository,
    ready_for_agents, reported_in, reported_risk, slug, some_config, some_review, some_task,
    task_in, task_log_repository, task_repository, with_playbooks, without_playbooks,
};
use crate::views::activity_view::{ActivityEntryView, ActivityView};
use crate::views::advance_view::AdvanceView;
use crate::views::archive_stats_view::{ArchiveStatsView, CostByPhaseView};
use crate::views::archive_view::{ArchiveCountsView, ArchiveView, ArchivedTaskView};
use crate::views::attachment_view::{AttachmentContentView, AttachmentView};
use crate::views::branch_changes_view::BranchChangesView;
use crate::views::comment_view::{CommentListView, CommentView};
use crate::views::config_view::ConfigView;
use crate::views::finding_view::{FindingListView, FindingView};
use crate::views::followed_log_view::FollowedLogView;
use crate::views::gate_view::{GateCheckView, GateView};
use crate::views::history_view::HistoryView;
use crate::views::init_view::InitView;
use crate::views::instructions_view::InstructionsView;
use crate::views::log_view::{LogListView, LogSummaryView, LogView};
use crate::views::phase_clock_view::PhaseClockView;
use crate::views::plan_gap_view::PlanGapView;
use crate::views::plan_progress_view::PlanProgressView;
use crate::views::plan_view::{PlanFileView, PlanView};
use crate::views::project_board_view::{ProjectBoardListView, ProjectBoardView};
use crate::views::project_view::{ProjectListView, ProjectView};
use crate::views::pull_request_status_view::{CiCheckView, PullRequestStatusView};
use crate::views::question_view::{QuestionListView, QuestionView};
use crate::views::readiness_view::ReadinessView;
use crate::views::remove_view::RemoveView;
use crate::views::route_view::RouteView;
use crate::views::task_view::{TaskListView, TaskView};
use crate::views::timeline_view::{SessionUsageView, TimelineEntryView, TimelineView};
use crate::wiring::{Ports, TestWiring};

#[test]
fn it_should_initialise_the_factory() {
    let dir = TestFactoryDir::new();
    let configs = TomlConfigRepository::new(dir.paths());

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file: dir.paths().config_file().display().to_string(),
            readiness: without_playbooks(),
        }))
    );
    assert_eq!(
        configs.find().unwrap(),
        Some(FactoryConfig::initial(dir.paths().root()))
    );
}

#[test]
fn it_should_initialise_the_repository_of_the_directory_whatever_project_is_named() {
    let dir = TestFactoryDir::new();
    let configs = TomlConfigRepository::new(dir.paths());

    let response = api(&dir).execute(&here(&dir).named("api"), Command::Init);

    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file: dir.paths().config_file().display().to_string(),
            readiness: without_playbooks(),
        }))
    );
    assert_eq!(
        configs.find().unwrap(),
        Some(FactoryConfig::initial(dir.paths().root()))
    );
}

#[test]
fn it_should_report_readiness_after_init() {
    let dir = TestFactoryDir::new();
    let config_file = dir.paths().config_file().display().to_string();

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "initialised with base branch 'main'; declare the build, test and lint commands in \
             {config_file}\n\
             not ready to run tasks yet:\n{}",
            without_playbooks()
                .missing
                .iter()
                .map(|item| format!("  - {item}\n"))
                .collect::<String>()
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Init(InitView {
            created: true,
            base_branch: "main".to_string(),
            config_file,
            readiness: without_playbooks(),
        }))
    );
}

#[test]
fn it_should_report_a_project_ready_on_init_if_nothing_is_missing() {
    let dir = TestFactoryDir::new();
    let configs = config_repository(&dir, &declared());
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(response, reinitialised(&dir, vec![]));
    assert_eq!(configs.find().unwrap(), Some(declared()));
}

#[test]
fn it_should_report_what_is_missing_on_init_in_readiness_order() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        verification: PhaseConfig::with_playbook("go-audit"),
        agent: AgentConfig {
            timeout_minutes: 0,
            ..AgentConfig::default()
        },
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        agents: Arc::new(InMemoryAgentRunner::missing(
            "the agent's command `claude` was not found; install it, or set `command` under \
             [agent] in the config",
        )),
        pull_requests: Arc::new(FakePullRequestRepository::unreachable(
            "`gh` is not logged in to GitHub; run `gh auth login`",
        )),
        programs: Arc::new(FakeProgramFinder::without(&["git", "cargo"])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`git` was not found in the factory server's PATH; install it".to_string(),
                "the agent's command `claude` was not found; install it, or set `command` under \
                 [agent] in the config"
                    .to_string(),
                "`gh` is not logged in to GitHub; run `gh auth login`".to_string(),
                "`timeout_minutes` under [agent] must be at least 1".to_string(),
                "`cargo`, run by the build command, was not found in the factory server's PATH \
                 (/usr/bin:/bin)"
                    .to_string(),
                "playbook 'go-audit' not found; create go-audit.md in the playbooks directory \
                 (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                    .to_string(),
            ]
        )
    );
}

#[test]
fn it_should_report_a_zero_timeout_of_each_agent_table_on_init_in_order() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            timeout_minutes: Some(0),
            ..PhaseAgentConfig::default()
        }),
        agent: AgentConfig {
            timeout_minutes: 0,
            ..AgentConfig::default()
        },
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        pull_requests: Arc::new(FakePullRequestRepository::unreachable(
            "`gh` is not logged in to GitHub; run `gh auth login`",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`gh` is not logged in to GitHub; run `gh auth login`".to_string(),
                "`timeout_minutes` under [agent] must be at least 1".to_string(),
                "`timeout_minutes` under [building.agent] must be at least 1".to_string(),
            ]
        )
    );
}

#[test]
fn it_should_report_each_mcp_server_claude_code_does_not_define_on_init() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["playwright".to_string(), "nope".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::with(vec![McpServer {
            name: "playwright".to_string(),
            definition: serde_json::json!({"command": "npx"}),
        }])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "MCP server `nope` in `mcp_servers` under [building.agent] is not in Claude \
                 Code's MCP config; add it with `claude mcp add`, or remove it"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_an_unreadable_mcp_config_once_on_init() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["docs".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        publishing: PhaseConfig::with_playbook("pr-with-evidence").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec!["playwright".to_string()]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::unreadable(
            "/home/me/.claude.json is not JSON",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "could not read Claude Code's MCP config: /home/me/.claude.json is not JSON"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_not_read_the_mcp_config_on_init_if_no_table_names_a_server() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            mcp_servers: Some(vec![]),
            ..PhaseAgentConfig::default()
        }),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        mcp_servers: Arc::new(FakeMcpServerRepository::unreadable(
            "/home/me/.claude.json is not JSON",
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(response, reinitialised(&dir, vec![]));
}

#[test]
fn it_should_report_a_missing_set_playbook_on_init_with_its_expected_file() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("typescript/build"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "playbook 'typescript/build' not found; create typescript/build.md in the \
                 playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_an_invalid_playbook_name_on_init_with_the_rule() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        verification: PhaseConfig::with_playbook("a/b/c"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);

    let response = api(&dir).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "playbook name must be <name> or <set>/<name>, each part kebab-case, starting \
                 with a letter and at most 50 characters: 'a/b/c'"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_report_on_init_the_check_that_needs_a_missing_program() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        planning: PhaseConfig::with_playbook("openspec-plan")
            .with_check("plan validates", "openspec validate {task} --strict"),
        ..declared()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let ports = Ports {
        programs: Arc::new(FakeProgramFinder::without(&["openspec"])),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).execute(&here(&dir), Command::Init);

    assert_eq!(
        response,
        reinitialised(
            &dir,
            vec![
                "`openspec`, run by the planning check 'plan validates', was not found in the \
                 factory server's PATH (/usr/bin:/bin)"
                    .to_string()
            ]
        )
    );
}

#[test]
fn it_should_add_a_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(some_task(), 1))))
    );
    assert_eq!(tasks.list().unwrap(), vec![numbered(some_task(), 1)]);
}

#[test]
fn it_should_number_the_first_task_of_a_project_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 1))))
    );
}

#[test]
fn it_should_number_a_new_task_after_the_highest() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[
            numbered(unnumbered_task("first", 1), 1),
            numbered(unnumbered_task("third", 3), 3),
        ],
    );

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 4))))
    );
}

#[test]
fn it_should_number_unnumbered_tasks_before_adding_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[unnumbered_task("younger", 5), unnumbered_task("older", 1)],
    );

    let response = api(&dir).execute(&here(&dir), add_command());

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(new_one(), 3))))
    );
    assert_eq!(
        numbers_of(&tasks)[1..],
        [
            ("older".to_string(), Some(1)),
            ("younger".to_string(), Some(2))
        ]
    );
}

#[test]
fn it_should_number_unnumbered_tasks_by_creation_date() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[
            unnumbered_task("c-newest", 9),
            unnumbered_task("a-oldest", 1),
            unnumbered_task("b-middle", 5),
        ],
    );

    let response = api(&dir).execute(&here(&dir), Command::NumberTasks);

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![
            idle(numbered(unnumbered_task("a-oldest", 1), 1)),
            idle(numbered(unnumbered_task("b-middle", 5), 2)),
            idle(numbered(unnumbered_task("c-newest", 9), 3)),
        ])))
    );
    assert_eq!(
        numbers_of(&tasks),
        vec![
            ("a-oldest".to_string(), Some(1)),
            ("b-middle".to_string(), Some(2)),
            ("c-newest".to_string(), Some(3)),
        ]
    );
}

#[test]
fn it_should_number_unnumbered_tasks_after_the_highest_number() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[
            numbered(unnumbered_task("old", 1), 5),
            unnumbered_task("two", 2),
            unnumbered_task("three", 3),
        ],
    );

    api(&dir)
        .execute(&here(&dir), Command::NumberTasks)
        .unwrap();

    assert_eq!(
        numbers_of(&tasks),
        vec![
            ("old".to_string(), Some(5)),
            ("two".to_string(), Some(6)),
            ("three".to_string(), Some(7)),
        ]
    );
}

#[test]
fn it_should_keep_the_number_of_a_numbered_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let stored = [
        numbered(unnumbered_task("a", 1), 4),
        numbered(unnumbered_task("b", 2), 2),
    ];
    let tasks = task_repository(&dir, &stored);

    api(&dir)
        .execute(&here(&dir), Command::NumberTasks)
        .unwrap();

    assert_eq!(
        numbers_of(&tasks),
        vec![("a".to_string(), Some(4)), ("b".to_string(), Some(2))]
    );
}

#[test]
fn it_should_add_a_task_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &FactoryConfig::initial(dir.paths().root()));
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView::from(numbered(some_task(), 1))))
    );
    assert_eq!(tasks.list().unwrap(), vec![numbered(some_task(), 1)]);
}

#[test]
fn it_should_move_a_task_to_planning() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[some_task()]);
    let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            ..ports(&dir)
        },
    );
    let expected = Task {
        phase: Phase::Planning,
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..after(
            some_task(),
            "started",
            Phase::Backlog,
            Phase::Planning,
            None,
        )
    };

    let response = api.execute(&here(&dir), Command::Plan { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(worktrees.list(), vec![Worktree::for_task(&slug(), "main")]);
}

#[test]
fn it_should_refuse_to_plan_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let worktrees = Arc::new(InMemoryWorktreeRepository::empty());
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Plan { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            format!(
                "project 'repository' is not ready: {}",
                without_playbooks().missing.join("; ")
            )
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
    assert_eq!(worktrees.list(), vec![]);
}

#[test]
fn it_should_refuse_to_plan_a_task_not_in_backlog_before_checking_readiness() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);

    let response = api(&dir).execute(&here(&dir), Command::Plan { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot plan a task in building"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
}

#[test]
fn it_should_refuse_to_build_in_a_project_that_is_not_ready() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);

    let response = api(&dir).execute(&here(&dir), Command::Build { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            format!(
                "project 'repository' is not ready: {}",
                without_playbooks().missing.join("; ")
            )
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::ReadyToBuild)]);
}

#[test]
fn it_should_start_the_build_of_an_approved_plan() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
    let expected = Task {
        phase: Phase::Building,
        ..after(
            task_in(Phase::ReadyToBuild),
            "approved",
            Phase::ReadyToBuild,
            Phase::Building,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), Command::Build { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_a_plan_back_with_feedback() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::ReadyToBuild)]);
    let command = Command::Feedback {
        task: task(),
        text: "split the migration out".to_string(),
    };
    let expected = Task {
        phase: Phase::Planning,
        ..after(
            task_in(Phase::ReadyToBuild),
            "feedback",
            Phase::ReadyToBuild,
            Phase::Planning,
            Some("split the migration out"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_answer_a_blocked_task() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 question".to_string()),
        ..task_in(Phase::Planning)
    };
    let tasks = task_repository(&dir, &[waiting]);
    let questions = question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![QuestionAnswer {
            question: "Q1".to_string(),
            answer: "b".to_string(),
        }],
        decisions: vec![],
        comment: Some("and keep it small".to_string()),
    };
    let expected = Task {
        comment: Some("and keep it small".to_string()),
        ..after(
            task_in(Phase::Planning),
            "answered",
            Phase::Planning,
            Phase::Planning,
            Some("Q1=b; and keep it small"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        questions.list(&slug()).unwrap(),
        vec![Question {
            answer: Some("b".to_string()),
            ..question("Q1", QuestionStatus::Answered)
        }]
    );
}

#[test]
fn it_should_fail_to_answer_with_an_unknown_decision() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Verification)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F1".to_string(),
            decision: "maybe".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown decision 'maybe'; expected one of: fix, leave, plan"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
}

#[test]
fn it_should_fail_to_decide_plan_on_a_finding_in_revise() {
    let dir = TestFactoryDir::new();
    let waiting = Task {
        blocked: Some("1 finding needs a decision".to_string()),
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let needing = Finding {
        asked_human: true,
        ..finding("F3", FindingStatus::NeedsDecision)
    };
    let findings = finding_repository(&dir, std::slice::from_ref(&needing));
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F3".to_string(),
            decision: "plan".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::PlanNotAllowed,
            "a task in revise cannot go back to planning; decide fix or leave, or record a follow-up"
        ))
    );
    assert_eq!(
        (tasks.list().unwrap(), findings.list(&slug()).unwrap()),
        (vec![waiting], vec![needing])
    );
}

#[test]
fn it_should_refuse_an_unknown_decision_word_before_checking_the_task_is_blocked() {
    let dir = TestFactoryDir::new();
    let working = task_in(Phase::Verification);
    let tasks = task_repository(&dir, std::slice::from_ref(&working));
    finding_repository(&dir, &[finding("F1", FindingStatus::Left)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![FindingDecision {
            finding: "F1".to_string(),
            decision: "maybe".to_string(),
        }],
        comment: None,
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown decision 'maybe'; expected one of: fix, leave, plan"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![working]);
}

#[test]
fn it_should_refuse_an_empty_answer_with_decisions_pending_while_findings_wait() {
    let dir = TestFactoryDir::new();
    let working = task_in(Phase::Verification);
    let tasks = task_repository(&dir, std::slice::from_ref(&working));
    finding_repository(&dir, &[finding("F2", FindingStatus::NeedsDecision)]);
    let command = Command::Answer {
        task: task(),
        answers: vec![],
        decisions: vec![],
        comment: Some("looks fine".to_string()),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::DecisionsPending,
            "F2 wait(s) for a decision: factory answer add-due-dates F2=<fix|leave|plan>"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![working]);
}

#[test]
fn it_should_close_a_task_in_review_whose_pull_request_is_merged() {
    let blocked_cleanup = Task {
        blocked: Some("the worktree has 1 uncommitted file(s)".to_string()),
        ..task_in(Phase::Merging)
    };
    let closings = [task_in(Phase::Review), blocked_cleanup].map(|closing| {
        let dir = TestFactoryDir::new();
        config_repository(&dir, &some_config());
        let tasks = task_repository(&dir, std::slice::from_ref(&closing));
        let merged = PullRequest {
            url: "https://example.test/pr/1".to_string(),
            state: PullRequestState::Merged,
            head: String::new(),
        };
        let api = api_over(
            &dir,
            Ports {
                pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), merged)),
                ..ports(&dir)
            },
        );
        let expected = Task {
            phase: Phase::Closed,
            blocked: None,
            ..after(
                closing.clone(),
                "closed",
                closing.phase,
                Phase::Closed,
                None,
            )
        };

        let response = api.execute(&here(&dir), Command::Close { task: task() });

        (response, tasks.list().unwrap(), expected)
    });

    closings
        .into_iter()
        .for_each(|(response, stored, expected)| {
            assert_eq!(
                (response, stored),
                (
                    Ok(Reply::Task(TaskView::from(expected.clone()))),
                    vec![expected]
                )
            );
        });
}

#[test]
fn it_should_cancel_a_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let command = Command::Cancel {
        task: task(),
        force: false,
    };
    let expected = Task {
        phase: Phase::Cancelled,
        ..after(
            some_task(),
            "cancelled",
            Phase::Backlog,
            Phase::Cancelled,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_the_agent_at_work_on_a_task_it_cancels() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(
        PROJECT,
        SLUG,
        "/logs/20260101T000000Z-planning.jsonl",
    ));
    let command = Command::Cancel {
        task: task(),
        force: false,
    };
    let expected = Task {
        phase: Phase::Cancelled,
        ..after(
            some_task(),
            "cancelled",
            Phase::Backlog,
            Phase::Cancelled,
            None,
        )
    };

    let response = (api(&dir).supervised_by(supervisor.clone())).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        (
            supervisor.sessions_at_work(),
            supervisor.halted(),
            supervisor.problems()
        ),
        (vec![], vec![], vec![])
    );
}

#[test]
fn it_should_record_a_problem_if_a_cancel_that_stopped_an_agent_is_refused() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let building = task_in(Phase::Building);
    let tasks = task_repository(&dir, std::slice::from_ref(&building));
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(
        PROJECT,
        SLUG,
        "/logs/20260101T000000Z-building.jsonl",
    ));
    let api = api_over(&dir, with_uncommitted_work(&dir)).supervised_by(supervisor.clone());
    let command = Command::Cancel {
        task: task(),
        force: false,
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Err(work_would_be_lost()));
    assert_eq!(tasks.list().unwrap(), vec![building]);
    assert_eq!(
        (supervisor.halted(), supervisor.problems()),
        (
            vec![],
            vec![(
                supervised_task(),
                format!(
                    "the agent was stopped for a cancel that was refused: {}",
                    work_would_be_lost().message
                )
            )]
        )
    );
}

#[test]
fn it_should_record_no_problem_if_a_refused_cancel_stopped_no_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Building)]);
    let supervisor = Arc::new(InMemoryAgentSupervisor::default());
    let api = api_over(&dir, with_uncommitted_work(&dir)).supervised_by(supervisor.clone());
    let command = Command::Cancel {
        task: task(),
        force: false,
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Err(work_would_be_lost()));
    assert_eq!(
        (supervisor.halted(), supervisor.problems()),
        (vec![], vec![])
    );
}

#[test]
fn it_should_remove_a_task_and_forget_its_lock() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Cancelled)]);

    let response = api(&dir).execute(&here(&dir), Command::Remove { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Removed(RemoveView {
            slug: "add-due-dates".to_string(),
            phase: "cancelled".to_string(),
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![]);
    assert_eq!(files_in(&dir.paths().tasks_dir()), Vec::<String>::new());
}

#[test]
fn it_should_edit_a_backlog_task() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, &[titled]);
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));
    let command = Command::Edit {
        task: task(),
        description: "  Add due dates and an overdue filter ".to_string(),
    };
    let later = now() + chrono::Duration::hours(1);
    let expected = Task {
        description: TaskDescription::new("Add due dates and an overdue filter").unwrap(),
        title: None,
        history: [
            some_task().history,
            vec![HistoryEntry {
                details: None,
                at: later,
                event: "edited".to_string(),
                from: Phase::Backlog,
                to: Phase::Backlog,
                note: None,
            }],
        ]
        .concat(),
        updated_at: later,
        ..some_task()
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_leave_the_task_as_it_was_if_the_description_is_the_same() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&titled));
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));
    let command = Command::Edit {
        task: task(),
        description: "  Add due dates \n".to_string(),
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(titled.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![titled]);
}

#[test]
fn it_should_fail_to_edit_a_task_that_started_planning() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    let command = Command::Edit {
        task: task(),
        description: "Add due dates and an overdue filter".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot edit a task in planning"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

#[test]
fn it_should_fail_to_edit_if_description_is_blank() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let command = Command::Edit {
        task: task(),
        description: "  ".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "task description must not be empty"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_edit_a_missing_task() {
    let dir = TestFactoryDir::new();
    let command = Command::Edit {
        task: task(),
        description: "Add due dates and an overdue filter".to_string(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}

#[test]
fn it_should_title_a_task() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );
    let expected = Task {
        title: Some(TaskTitle::new("Due dates for todos").unwrap()),
        ..some_task()
    };

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(
        agent
            .prompts()
            .iter()
            .map(|prompt| prompt.contains("Add due dates"))
            .collect::<Vec<bool>>(),
        vec![true]
    );
}

#[test]
fn it_should_skip_titling_if_the_task_has_a_title() {
    let dir = TestFactoryDir::new();
    let titled = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&titled));
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(titled.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![titled]);
    assert_eq!(agent.prompts(), Vec::<String>::new());
}

#[test]
fn it_should_fail_to_title_if_the_agent_fails() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let api = api_over(
        &dir,
        Ports {
            app_agent: Arc::new(InMemoryAppAgent::failing("not logged in")),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::TitleFailed,
            "no title could be made: not logged in"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_title_if_the_agent_answers_nothing() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[some_task()]);
    let api = api_over(
        &dir,
        Ports {
            app_agent: Arc::new(InMemoryAppAgent::answering("\n  \n")),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::TitleFailed,
            "no title could be made: task title must not be empty"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_title_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    let agent = Arc::new(InMemoryAppAgent::answering("Due dates for todos"));
    let api = api_over(
        &dir,
        Ports {
            app_agent: agent.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Title { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
    assert_eq!(agent.prompts(), Vec::<String>::new());
}

#[test]
fn it_should_record_the_outcome_of_a_phase() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
    let command = Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk: RiskInput::default(),
    };
    let expected = after(
        reported_in(Phase::Building, Outcome::Done, None),
        "reported done",
        Phase::Building,
        Phase::Building,
        None,
    );

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_store_the_risk_reported_with_done_once_the_gate_passes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: String::new(),
    };
    let api = api_over(
        &dir,
        Ports {
            pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), open)),
            ..ports(&dir)
        },
    );
    let report = Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk: RiskInput {
            complexity: Some("medium".to_string()),
            complexity_reason: Some("touches the scheduler".to_string()),
            deploy_steps: true,
            manual_rollback: false,
        },
    };
    let risk = RiskReport {
        complexity: Complexity::Medium,
        reason: "touches the scheduler".to_string(),
        deploy_steps: true,
        manual_rollback: false,
    };
    let reported = after(
        task_in(Phase::Publishing),
        "reported done",
        Phase::Publishing,
        Phase::Publishing,
        None,
    );
    let expected = Task {
        phase: Phase::Review,
        reported_risks: vec![ReportedRisk {
            at: now(),
            phase: Phase::Publishing,
            risk,
        }],
        pull_request_url: Some("https://example.test/pr/1".to_string()),
        ..after(reported, "done", Phase::Publishing, Phase::Review, None)
    };

    api.execute(&here(&dir), report).unwrap();
    let response = api.execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "publishing".to_string(),
            to: "review".to_string(),
            moved: true,
            blocked: None,
            waits_on: "pull-request".to_string(),
            checks: vec![
                check("questions answered", "no questions"),
                check("pull request open", "https://example.test/pr/1"),
            ],
            next_steps: vec!["factory route add-due-dates human".to_string()],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

fn risk_input(complexity: Option<&str>, reason: Option<&str>, deploy_steps: bool) -> RiskInput {
    RiskInput {
        complexity: complexity.map(String::from),
        complexity_reason: reason.map(String::from),
        deploy_steps,
        manual_rollback: false,
    }
}

fn report_done(risk: RiskInput) -> Command {
    Command::Report {
        task: task(),
        outcome: "done".to_string(),
        reason: None,
        risk,
    }
}

#[test]
fn it_should_move_a_task_back_to_review_when_revise_is_done() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let earlier = ReportedRisk {
        at: now(),
        phase: Phase::Publishing,
        risk: RiskReport {
            complexity: Complexity::Low,
            reason: "a one-line fix".to_string(),
            deploy_steps: false,
            manual_rollback: false,
        },
    };
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        reported_risks: vec![earlier.clone()],
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));
    let risk = risk_input(Some("high"), Some("reworked the scheduler"), false);
    let high = RiskReport {
        complexity: Complexity::High,
        reason: "reworked the scheduler".to_string(),
        deploy_steps: false,
        manual_rollback: false,
    };
    let reported = after(
        revising,
        "reported done",
        Phase::Revise,
        Phase::Revise,
        None,
    );
    let expected = Task {
        phase: Phase::Review,
        reported_risks: vec![
            earlier,
            ReportedRisk {
                at: now(),
                phase: Phase::Revise,
                risk: high.clone(),
            },
        ],
        ..after(reported.clone(), "done", Phase::Revise, Phase::Review, None)
    };
    let answered = Task {
        reported: Some(Report {
            outcome: Outcome::Done,
            note: None,
            risk: Some(high),
        }),
        ..reported
    };

    let reporting = api.execute(&here(&dir), report_done(risk));
    let response = api.execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(reporting, Ok(Reply::Task(TaskView::from(answered))));
    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "revise".to_string(),
            to: "review".to_string(),
            moved: true,
            blocked: None,
            waits_on: "pull-request".to_string(),
            checks: vec![
                check("questions answered", "no questions"),
                check("work pushed", "0a1b2c3 pushed"),
                check("comments answered", "no comments this round"),
                check("findings settled", "no findings"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                check("lint", "cargo clippy"),
            ],
            next_steps: vec!["factory route add-due-dates human".to_string()],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_fail_to_report_a_risk_outside_publishing_and_revise() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Building)]);
    let risk = risk_input(Some("low"), Some("a one-line fix"), false);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::RiskNotReportable,
            "complexity is reported only with done in publishing or revise; the task is in building"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Building)]);
}

#[test]
fn it_should_fail_to_report_a_complexity_without_its_reason() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let risk = risk_input(Some("low"), Some("  "), false);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--complexity needs --complexity-reason"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Publishing)]);
}

#[test]
fn it_should_fail_to_report_risk_flags_without_a_complexity() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Publishing)]);
    let risk = risk_input(None, None, true);

    let response = api(&dir).execute(&here(&dir), report_done(risk));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--complexity-reason, --deploy-steps and --manual-rollback go with --complexity"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Publishing)]);
}

#[test]
fn it_should_advance_a_task_whose_gate_passes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let expected = Task {
        phase: Phase::ReadyToBuild,
        ..after(
            task_in(Phase::Planning),
            "done",
            Phase::Planning,
            Phase::ReadyToBuild,
            None,
        )
    };

    let response = api(&dir).execute(&here(&dir), Command::Advance { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Advance(AdvanceView {
            slug: "add-due-dates".to_string(),
            from: "planning".to_string(),
            to: "ready-to-build".to_string(),
            moved: true,
            blocked: None,
            waits_on: "human".to_string(),
            checks: vec![check("questions answered", "no questions")],
            next_steps: vec![
                "factory build add-due-dates".to_string(),
                "factory feedback add-due-dates \"<text>\"".to_string()
            ],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ask_a_question() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let questions = question_repository(&dir, &[]);
    let command = Command::QuestionAdd {
        task: task(),
        question: QuestionInput {
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            options: vec!["no-op, exit 0".to_string(), "error, exit 1".to_string()],
            recommendation: "a".to_string(),
        },
    };
    let expected = question("Q1", QuestionStatus::Open);

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Question(QuestionView::from(expected.clone())))
    );
    assert_eq!(questions.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_ask_a_question_in_revise() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let questions = question_repository(&dir, &[]);
    let command = Command::QuestionAdd {
        task: task(),
        question: QuestionInput {
            question: "What happens to a todo that is already done?".to_string(),
            context: Some("It decides the exit code scripts rely on.".to_string()),
            options: vec!["no-op, exit 0".to_string(), "error, exit 1".to_string()],
            recommendation: "a".to_string(),
        },
    };
    let expected = Question {
        phase: Phase::Revise,
        ..question("Q1", QuestionStatus::Open)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Question(QuestionView::from(expected.clone())))
    );
    assert_eq!(questions.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_record_a_finding() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[]);
    let command = Command::FindingAdd {
        task: task(),
        finding: FindingInput {
            severity: "high".to_string(),
            category: "correctness".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: "needs-decision".to_string(),
            risk: Some("changes the error path".to_string()),
            recommendation: Some("fix".to_string()),
        },
    };
    let expected = Finding {
        asked_human: true,
        ..finding("F1", FindingStatus::NeedsDecision)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Finding(FindingView::from(expected.clone())))
    );
    assert_eq!(findings.list(&slug()).unwrap(), vec![expected]);
}

#[test]
fn it_should_record_a_finding_in_revise() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let earlier = vec![
        finding("F1", FindingStatus::Fixed),
        finding("F2", FindingStatus::Left),
    ];
    let findings = finding_repository(&dir, &earlier);
    let command = Command::FindingAdd {
        task: task(),
        finding: FindingInput {
            severity: "high".to_string(),
            category: "correctness".to_string(),
            location: "src/todo.rs:42".to_string(),
            summary: "done flag not persisted on error".to_string(),
            status: "needs-decision".to_string(),
            risk: Some("changes the error path".to_string()),
            recommendation: Some("fix".to_string()),
        },
    };
    let expected = Finding {
        asked_human: true,
        ..finding("F3", FindingStatus::NeedsDecision)
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Finding(FindingView::from(expected.clone())))
    );
    assert_eq!(
        findings.list(&slug()).unwrap(),
        [earlier, vec![expected]].concat()
    );
}

#[test]
fn it_should_mark_findings_as_fixed() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let findings = finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);
    let command = Command::FindingFixed {
        task: task(),
        ids: vec!["F1".to_string()],
    };
    let expected = vec![finding("F1", FindingStatus::Fixed)];

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Findings(FindingListView::new(
            &slug(),
            expected.clone()
        )))
    );
    assert_eq!(findings.list(&slug()).unwrap(), expected);
}

#[test]
fn it_should_fail_to_change_a_task_if_slug_is_invalid() {
    let dir = TestFactoryDir::new();

    let response = api(&dir).execute(
        &here(&dir),
        Command::Build {
            task: "../etc".to_string(),
        },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "task slug must be kebab-case, start with a letter and be at most 50 \
             characters: '../etc'"
        ))
    );
}

#[test]
fn it_should_list_every_project() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(&nowhere(home.path()), Query::Projects);

    assert_eq!(
        response,
        Ok(Reply::Projects(ProjectListView(vec![ProjectView {
            name: "todo-cli".to_string(),
            repository: "/code/todo-cli".to_string(),
            readiness: without_playbooks(),
        }])))
    );
}

#[test]
fn it_should_list_projects_with_their_readiness() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(&nowhere(home.path()), Query::Projects);

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "todo-cli  /code/todo-cli\n  not ready:\n{}",
            without_playbooks()
                .missing
                .iter()
                .map(|item| format!("    - {item}\n"))
                .collect::<String>()
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Projects(ProjectListView(vec![ProjectView {
            name: "todo-cli".to_string(),
            repository: "/code/todo-cli".to_string(),
            readiness: without_playbooks(),
        }])))
    );
}

#[test]
fn it_should_show_the_configuration_in_effect() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());

    let response = api(&dir).query(&here(&dir), Query::Config);

    assert_eq!(response, Ok(Reply::Config(ConfigView::from(some_config()))));
}

#[test]
fn it_should_list_the_tasks_of_the_project() {
    let dir = TestFactoryDir::new();
    let blocked = Task {
        blocked: Some("which format?".to_string()),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&blocked));

    let all = api(&dir).query(&here(&dir), Query::List { waiting: false });
    let waiting = api(&dir).query(&here(&dir), Query::List { waiting: true });

    assert_eq!(
        (all, waiting),
        (
            Ok(Reply::Tasks(TaskListView::all(vec![idle(blocked.clone())]))),
            Ok(Reply::Tasks(TaskListView::waiting(vec![idle(blocked)])))
        )
    );
}

#[test]
fn it_should_list_the_tasks_of_every_project() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    save(home.path(), "todo-cli", &[some_task()]);

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![TaskView::from(some_task())],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_list_every_project_with_its_readiness() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response.as_ref().map(ToString::to_string),
        Ok(format!(
            "todo-cli  (/code/todo-cli)\n\
             not ready: {}\n\
             no tasks; add one with `factory add \"<description>\"`\n",
            without_playbooks().missing.join("; ")
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_fail_to_list_every_project_if_a_project_is_named() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("todo-cli"),
        Query::ListAll { waiting: false },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "--all lists every project; it cannot be combined with --project"
        ))
    );
}

#[test]
fn it_should_show_a_task() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build"),
        ..some_config()
    };
    config_repository(&dir, &config);
    let rust_build = playbook(&dir, "rust-build", Phase::Building);
    playbook_repository(&dir, std::slice::from_ref(&rust_build));
    task_repository(&dir, &[task_in(Phase::Building)]);

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook: Some(rust_build.path.display().to_string()),
            ..TaskView::from(task_in(Phase::Building))
        }))
    );
}

#[test]
fn it_should_list_the_report_commands_of_an_agent_phase_with_the_risk_flags_where_asked() {
    let building_dir = TestFactoryDir::new();
    config_repository(&building_dir, &some_config());
    task_repository(&building_dir, &[task_in(Phase::Building)]);
    let revise_dir = TestFactoryDir::new();
    config_repository(&revise_dir, &some_config());
    task_repository(&revise_dir, &[task_in(Phase::Revise)]);

    let responses = [&building_dir, &revise_dir].map(|dir| {
        api(dir)
            .query(&here(dir), Query::Status { task: task() })
            .map(|reply| match reply {
                Reply::Task(view) => view.next_steps,
                other => panic!("not a task: {other:?}"),
            })
    });

    assert_eq!(
        responses,
        [
            Ok(vec![
                "factory report add-due-dates done".to_string(),
                "factory report add-due-dates plan-gap --reason \"<why>\"".to_string(),
                "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
            ]),
            Ok(vec![
                "factory comment add-due-dates <comment-id> \
                 <done|question|follow-up|finding> --note \"<one line>\""
                    .to_string(),
                "factory report add-due-dates done --complexity <low|medium|high> \
                 --complexity-reason \"<why>\""
                    .to_string(),
                "factory report add-due-dates needs-human --reason \"<why>\"".to_string(),
            ]),
        ]
    );
}

#[test]
fn it_should_show_the_route_and_next_steps_of_a_task_in_review() {
    let human_dir = TestFactoryDir::new();
    config_repository(&human_dir, &some_config());
    let waiting_for_approval = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanPath {
                file: "migrations/0003_due.sql".to_string(),
                glob: "migrations/**".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        reported_risks: vec![reported_risk(Complexity::Medium)],
        revise_rounds: 1,
        revise_reasons: vec![ReviseReason::Comments],
        waiting_for: Some(ReviewWait::Approval),
        ..task_in(Phase::Review)
    };
    task_repository(&human_dir, std::slice::from_ref(&waiting_for_approval));
    FileCommentRepository::new(human_dir.paths())
        .insert(
            &slug(),
            &ReviewComment {
                round: None,
                ..waiting_comment("c7")
            },
        )
        .unwrap();
    let auto_dir = TestFactoryDir::new();
    config_repository(&auto_dir, &some_config());
    let waiting_for_checks = Task {
        route: Some(Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        reported_risks: vec![reported_risk(Complexity::Low)],
        waiting_for: Some(ReviewWait::Checks),
        ..task_in(Phase::Review)
    };
    task_repository(&auto_dir, std::slice::from_ref(&waiting_for_checks));

    let responses = [&human_dir, &auto_dir]
        .map(|dir| api(dir).query(&here(dir), Query::Status { task: task() }));

    assert_eq!(
        responses,
        [
            Ok(Reply::Task(TaskView {
                task_dir: Some(human_dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                waits_on: "human".to_string(),
                next_steps: vec![
                    "factory approve add-due-dates".to_string(),
                    "factory route add-due-dates auto".to_string(),
                ],
                route: Some(RouteView {
                    kind: "human".to_string(),
                    reasons: vec!["touches migrations/0003_due.sql (migrations/**)".to_string()],
                    set_by_person: false,
                }),
                complexity: Some("medium".to_string()),
                revise_rounds: 1,
                review_round_cap: Some(3),
                revise_reasons: vec!["comments".to_string()],
                waiting_for: Some("approval".to_string()),
                comments_waiting: 1,
                ..TaskView::from(waiting_for_approval)
            })),
            Ok(Reply::Task(TaskView {
                task_dir: Some(auto_dir.paths().task_dir(&slug()).display().to_string()),
                attachments: Some(vec![]),
                waits_on: "pull-request".to_string(),
                next_steps: vec!["factory route add-due-dates human".to_string()],
                route: Some(RouteView {
                    kind: "auto".to_string(),
                    reasons: vec![],
                    set_by_person: false,
                }),
                complexity: Some("low".to_string()),
                revise_rounds: 0,
                review_round_cap: Some(3),
                revise_reasons: vec![],
                waiting_for: Some("checks".to_string()),
                comments_waiting: 0,
                ..TaskView::from(waiting_for_checks)
            })),
        ]
    );
}

#[test]
fn it_should_give_the_start_of_the_session_at_work() {
    let dir = TestFactoryDir::new();
    let working = Task {
        history: [
            some_task().history,
            vec![agent_started_at(60), agent_started_at(3600)],
        ]
        .concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&working));
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![TaskSummary {
            agent_running: true,
            agent_started_at: Some(now() + chrono::Duration::seconds(3600)),
            ..idle(working)
        }])))
    );
}

#[test]
fn it_should_give_no_start_when_no_agent_runs() {
    let dir = TestFactoryDir::new();
    let worked_on = Task {
        history: [some_task().history, vec![agent_started_at(60)]].concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&worked_on));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![idle(worked_on)])))
    );
}

#[test]
fn it_should_give_the_time_in_the_phase_of_a_task_at_work() {
    let dir = TestFactoryDir::new();
    let working = Task {
        history: [
            some_task().history,
            vec![
                happened_at(60, "started", Phase::Backlog, Phase::Planning),
                happened_at(120, "agent started", Phase::Planning, Phase::Planning),
            ],
        ]
        .concat(),
        ..task_in(Phase::Planning)
    };
    task_repository(&dir, std::slice::from_ref(&working));
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView {
            tasks: vec![TaskView {
                phase_clock: Some(PhaseClockView {
                    seconds: 0,
                    since: Some("2026-01-01T00:01:00+00:00".to_string()),
                }),
                ..TaskView::from(TaskSummary {
                    agent_running: true,
                    agent_started_at: Some(now() + chrono::Duration::seconds(120)),
                    ..idle(working)
                })
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_count_only_the_current_phase() {
    let dir = TestFactoryDir::new();
    let approved = Task {
        history: [
            some_task().history,
            vec![
                happened_at(0, "started", Phase::Backlog, Phase::Planning),
                happened_at(3600, "done", Phase::Planning, Phase::ReadyToBuild),
                happened_at(7200, "approved", Phase::ReadyToBuild, Phase::Building),
            ],
        ]
        .concat(),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&approved));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T02:00:00+00:00"))),
            ..TaskView::from(approved)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_while_the_task_waits_on_a_human() {
    let dir = TestFactoryDir::new();
    let waiting = waiting_on_a_human();
    task_repository(&dir, std::slice::from_ref(&waiting));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(600, None)),
            ..TaskView::from(waiting)
        })
    );
}

#[test]
fn it_should_start_the_phase_clock_again_once_a_human_answers() {
    let dir = TestFactoryDir::new();
    let answered = Task {
        blocked: None,
        history: [
            waiting_on_a_human().history,
            vec![happened_at(
                3600,
                "answered",
                Phase::Planning,
                Phase::Planning,
            )],
        ]
        .concat(),
        ..waiting_on_a_human()
    };
    task_repository(&dir, std::slice::from_ref(&answered));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(600, Some("2026-01-01T01:00:00+00:00"))),
            ..TaskView::from(answered)
        })
    );
}

#[test]
fn it_should_keep_the_phase_clock_running_while_the_gate_fails_under_the_cap() {
    let dir = TestFactoryDir::new();
    let failing = Task {
        failed_gates: 1,
        history: building_with(vec![happened_at(
            60,
            "gate failed",
            Phase::Building,
            Phase::Building,
        )]),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&failing));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T00:00:00+00:00"))),
            ..TaskView::from(failing)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_the_round_cap_is_passed() {
    let dir = TestFactoryDir::new();
    let capped = Task {
        failed_gates: 3,
        blocked: Some("round cap reached in building; gate failed: test".to_string()),
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "gate failed", Phase::Building, Phase::Building))
                .to_vec(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&capped));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, None)),
            ..TaskView::from(capped)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_the_worktree_is_lost() {
    let dir = TestFactoryDir::new();
    let lost = Task {
        blocked: Some("the task's worktree is missing".to_string()),
        history: building_with(vec![happened_at(
            300,
            "worktree missing",
            Phase::Building,
            Phase::Building,
        )]),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&lost));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(300, None)),
            ..TaskView::from(lost)
        })
    );
}

#[test]
fn it_should_stop_the_phase_clock_when_stalled_agents_pass_the_round_cap() {
    let dir = TestFactoryDir::new();
    let capped = Task {
        failed_gates: 3,
        blocked: Some("round cap reached in building; the agent left no report".to_string()),
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "agent stalled", Phase::Building, Phase::Building))
                .to_vec(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&capped));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, None)),
            ..TaskView::from(capped)
        })
    );
}

#[test]
fn it_should_count_the_rounds_again_once_a_human_answers() {
    let dir = TestFactoryDir::new();
    let resumed = Task {
        failed_gates: 1,
        history: building_with(
            [60, 120, 180]
                .map(|at| happened_at(at, "gate failed", Phase::Building, Phase::Building))
                .into_iter()
                .chain([
                    happened_at(600, "answered", Phase::Building, Phase::Building),
                    happened_at(660, "gate failed", Phase::Building, Phase::Building),
                ])
                .collect(),
        ),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, std::slice::from_ref(&resumed));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(180, Some("2026-01-01T00:10:00+00:00"))),
            ..TaskView::from(resumed)
        })
    );
}

#[test]
fn it_should_start_the_phase_clock_stopped_after_a_plan_gap() {
    let dir = TestFactoryDir::new();
    let replanning = Task {
        history: building_with(vec![
            happened_at(60, "plan-gap", Phase::Building, Phase::Planning),
            happened_at(120, "answered", Phase::Planning, Phase::Planning),
        ]),
        ..task_in(Phase::Planning)
    };
    task_repository(&dir, std::slice::from_ref(&replanning));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: Some(phase_clock(0, Some("2026-01-01T00:02:00+00:00"))),
            ..TaskView::from(replanning)
        })
    );
}

#[test]
fn it_should_say_where_a_plan_gap_sent_the_task_back_from() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))],
    );
    let api = api(&dir);
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook_problem: Some(NO_PLANNING_PLAYBOOK.to_string()),
            plan_gap: Some(PlanGapView {
                from: "building".to_string(),
                reason: Some(GAP.to_string()),
            }),
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_give_no_plan_gap_once_the_task_is_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(
        &dir,
        &[reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))],
    );
    let api = api(&dir);
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    api.execute(
        &here(&dir),
        Command::Answer {
            task: task(),
            answers: vec![],
            decisions: vec![],
            comment: Some("store dates as UTC".to_string()),
        },
    )
    .unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook_problem: Some(NO_PLANNING_PLAYBOOK.to_string()),
            plan_gap: None,
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_give_no_plan_gap_if_the_task_is_blocked_for_another_reason() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(
        &dir,
        &[Task {
            worktree_path: Some("/worktrees/add-due-dates".to_string()),
            ..reported_in(Phase::Building, Outcome::PlanGap, Some(GAP))
        }],
    );
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![]).without_worktree()),
            ..ports(&dir)
        },
    );
    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    api.execute(
        &here(&dir),
        Command::Answer {
            task: task(),
            answers: vec![],
            decisions: vec![],
            comment: None,
        },
    )
    .unwrap();
    run(&api, &dir).unwrap();
    let stored = tasks.list().unwrap().remove(0);

    let response = api.query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            playbook: Some(
                playbook(&dir, "openspec-plan", Phase::Planning)
                    .path
                    .display()
                    .to_string()
            ),
            blocked: Some(MISSING_WORKTREE.to_string()),
            plan_gap: None,
            ..TaskView::from(stored)
        }))
    );
}

#[test]
fn it_should_give_no_phase_clock_outside_the_phases_an_agent_works_in() {
    let dir = TestFactoryDir::new();
    let planned = task_in(Phase::ReadyToBuild);
    task_repository(&dir, std::slice::from_ref(&planned));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            phase_clock: None,
            ..TaskView::from(planned)
        })
    );
}

#[test]
fn it_should_show_the_history_of_a_task() {
    let dir = TestFactoryDir::new();
    let planned = after(
        some_task(),
        "started",
        Phase::Backlog,
        Phase::Planning,
        None,
    );
    task_repository(&dir, std::slice::from_ref(&planned));

    let response = api(&dir).query(&here(&dir), Query::History { task: task() });

    assert_eq!(
        response,
        Ok(Reply::History(HistoryView::from(planned.history)))
    );
}

#[test]
fn it_should_check_the_gate_without_moving_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);

    let response = api(&dir).query(&here(&dir), Query::Gate { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Gate(GateView {
            slug: "add-due-dates".to_string(),
            phase: "planning".to_string(),
            passed: true,
            checks: vec![check("questions answered", "no questions")],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

/// A comment of `revise_round` that a revise agent answered.
fn answered_comment(id: &str, round: u32) -> ReviewComment {
    ReviewComment {
        id: CommentId::new(id).unwrap(),
        author: CommentAuthor {
            login: "octocat".to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "Rename this".to_string(),
        created_at: now(),
        from_factory: false,
        round: Some(round),
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Done,
            note: "renamed".to_string(),
            finding: None,
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        }),
    }
}

/// A factory whose task's worktree is clean at the pull request's head.
fn pushed(dir: &TestFactoryDir, pull_request_head: &str) -> Ports {
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: pull_request_head.to_string(),
    };
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        pull_requests: Arc::new(FakePullRequestRepository::with(&slug(), open)),
        ..ports(dir)
    }
}

#[test]
fn it_should_pass_the_revise_gate_once_work_is_pushed_and_comments_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    comments
        .insert(&slug(), &answered_comment("c7", 1))
        .unwrap();
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));

    let response = api.query(&here(&dir), Query::Gate { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Gate(GateView {
            slug: "add-due-dates".to_string(),
            phase: "revise".to_string(),
            passed: true,
            checks: vec![
                check("questions answered", "no questions"),
                check("work pushed", "0a1b2c3 pushed"),
                check("comments answered", "2 comment(s) answered"),
                check("findings settled", "no findings"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                check("lint", "cargo clippy"),
            ],
        }))
    );
}

/// The `comments answered` check of the gate of a task in revise round 4
/// that went through the review cap once (`revise_rounds` is 1), whose
/// comment `r12` was answered in round 1 and `c20` was handed to round 4
/// and is answered when `c20_answered`.
fn comments_answered_in_round_four(c20_answered: bool) -> GateCheckView {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 4,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    let c20 = match c20_answered {
        true => answered_comment("c20", 4),
        false => ReviewComment {
            outcome: None,
            ..answered_comment("c20", 4)
        },
    };
    comments.insert(&slug(), &c20).unwrap();
    let api = api_over(&dir, pushed(&dir, FAKE_HEAD));

    let Ok(Reply::Gate(gate)) = api.query(&here(&dir), Query::Gate { task: task() }) else {
        panic!("the gate should reply");
    };
    gate.checks
        .into_iter()
        .find(|check| check.name == "comments answered")
        .expect("a comments answered check")
}

#[test]
fn it_should_check_only_the_current_round_s_comments_in_the_revise_gate() {
    let checks = [true, false].map(comments_answered_in_round_four);

    assert_eq!(
        checks,
        [
            check("comments answered", "1 comment(s) answered"),
            failing("comments answered", "unanswered: c20"),
        ]
    );
}

#[test]
fn it_should_give_only_the_new_round_s_comments_after_a_capped_task_is_answered() {
    let dir = TestFactoryDir::new();
    let revising = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        revise_rounds: 1,
        revise_round: 4,
        revise_reasons: vec![ReviseReason::Comments],
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    let new_comment = ReviewComment {
        body: "add a test".to_string(),
        round: Some(4),
        ..waiting_comment("c20")
    };
    [answered_comment("r12", 1), new_comment]
        .iter()
        .for_each(|comment| comments.insert(&slug(), comment).unwrap());

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    let said = response
        .and_then(InstructionsView::try_from)
        .map(|view| view.instructions);
    assert_eq!(
        said.as_ref().map(|text| (
            text.contains("Revise round 4: comments"),
            text.contains("c20 · "),
            text.contains("r12 · "),
        )),
        Ok((true, true, false))
    );
}

fn failing(name: &str, detail: &str) -> GateCheckView {
    GateCheckView {
        passed: false,
        ..check(name, detail)
    }
}

/// The revise gate of a task in its first round, with `round` its comments.
fn revise_gate(pull_request_head: &str, round: &[ReviewComment]) -> Result<Reply, ApiError> {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    round
        .iter()
        .for_each(|comment| comments.insert(&slug(), comment).unwrap());
    api_over(&dir, pushed(&dir, pull_request_head)).query(&here(&dir), Query::Gate { task: task() })
}

fn revise_gate_view(pushed: GateCheckView, answered: GateCheckView) -> Reply {
    Reply::Gate(GateView {
        slug: "add-due-dates".to_string(),
        phase: "revise".to_string(),
        passed: false,
        checks: vec![
            check("questions answered", "no questions"),
            pushed,
            answered,
            check("findings settled", "no findings"),
            check("build", "cargo build"),
            check("test", "cargo test"),
            check("lint", "cargo clippy"),
        ],
    })
}

#[test]
fn it_should_record_a_comment_outcome_and_post_its_reply() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let waiting = ReviewComment {
        outcome: None,
        ..answered_comment("r12", 1)
    };
    let comments = FileCommentRepository::new(dir.paths());
    comments.insert(&slug(), &waiting).unwrap();
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "done".to_string(),
            note: "renamed".to_string(),
            reply: Some("Renamed in 3f2a1c0.".to_string()),
            finding: None,
            question: None,
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            reply: Some(CommentId::new("r901").unwrap()),
            ..answered_comment("r12", 1).outcome.unwrap()
        }),
        ..waiting
    };
    let reply = ReviewComment::posted_by_factory(
        CommentId::new("r901").unwrap(),
        CommentAuthor {
            login: "factory".to_string(),
            bot: true,
        },
        "Renamed in 3f2a1c0.".to_string(),
        now(),
    );

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        pull_requests.replies(),
        vec![(
            CommentId::new("r12").unwrap(),
            "Renamed in 3f2a1c0.".to_string()
        )]
    );
    assert_eq!(comments.list(&slug()).unwrap(), vec![answered, reply]);
    assert_eq!(
        tasks.list().unwrap(),
        vec![after(
            revising,
            "comment r12 done",
            Phase::Revise,
            Phase::Revise,
            Some("renamed")
        )]
    );
}

/// A task in its first revise round whose comment `id` waits for an
/// outcome.
fn revising_with_waiting(dir: &TestFactoryDir, id: &str) -> Task {
    config_repository(dir, &some_config());
    let revising = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..task_in(Phase::Revise)
    };
    task_repository(dir, std::slice::from_ref(&revising));
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &waiting_comment(id))
        .unwrap();
    revising
}

fn waiting_comment(id: &str) -> ReviewComment {
    ReviewComment {
        outcome: None,
        ..answered_comment(id, 1)
    }
}

fn comment_command(id: &str, outcome: &str, note: &str) -> Command {
    Command::Comment {
        task: task(),
        comment: id.to_string(),
        outcome: CommentOutcomeInput {
            outcome: outcome.to_string(),
            note: note.to_string(),
            reply: None,
            finding: None,
            question: None,
        },
    }
}

#[test]
fn it_should_create_a_linked_backlog_task_for_a_follow_up() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");
    let tasks = FileTaskRepository::new(dir.paths());
    let follow_up = TaskSlug::new("export-todos-as-csv").unwrap();
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::FollowUp,
            note: "Export todos as CSV".to_string(),
            finding: None,
            question: None,
            follow_up: Some(follow_up.clone()),
            reply: None,
            at: now(),
        }),
        ..waiting_comment("c7")
    };
    let child = Task {
        follow_up_of: Some(slug()),
        ..Task::create(
            follow_up.clone(),
            TaskDescription::new("Export todos as CSV").unwrap(),
            now(),
        )
        .with_number(TaskNumber::new(1).unwrap())
    };
    let parent = after(
        revising,
        "comment c7 follow-up",
        Phase::Revise,
        Phase::Revise,
        Some("Export todos as CSV (follow-up export-todos-as-csv)"),
    );

    let response = api(&dir).execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV"),
    );

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        (
            tasks.find(&slug()).unwrap(),
            tasks.find(&follow_up).unwrap()
        ),
        (Some(parent), Some(child))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_create_a_follow_up_only_once_no_other_task_is_being_created() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let creating = TaskLocks::new(dir.paths()).acquire_creation().unwrap();
    let (sent, recorded) = std::sync::mpsc::channel();

    std::thread::scope(|scope| {
        let dir = &dir;
        scope.spawn(move || {
            let response = api(dir).execute(
                &here(dir),
                comment_command("c7", "follow-up", "Export todos as CSV"),
            );
            sent.send(response.is_ok()).unwrap();
        });
        let while_creating = recorded.recv_timeout(std::time::Duration::from_millis(300));
        drop(creating);

        assert_eq!(
            (while_creating.ok(), recorded.recv().ok()),
            (None, Some(true))
        );
    });
}

#[test]
fn it_should_create_the_follow_up_once_if_its_outcome_is_recorded_again() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let tasks = FileTaskRepository::new(dir.paths());
    let api = api(&dir);
    let follow_up = TaskSlug::new("export-todos-as-csv").unwrap();

    let first = api.execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV"),
    );
    let again = api.execute(
        &here(&dir),
        comment_command("c7", "follow-up", "Export todos as CSV files"),
    );

    let follow_ups = |reply: Result<Reply, ApiError>| match reply {
        Ok(Reply::Comment(view)) => view.outcome.and_then(|outcome| outcome.follow_up),
        _ => None,
    };
    assert_eq!(
        (follow_ups(first), follow_ups(again)),
        (
            Some("export-todos-as-csv".to_string()),
            Some("export-todos-as-csv".to_string())
        )
    );
    assert_eq!(
        tasks
            .list()
            .unwrap()
            .into_iter()
            .map(|task| (task.slug, task.follow_up_of))
            .collect::<Vec<_>>(),
        vec![(slug(), None), (follow_up, Some(slug()))]
    );
}

#[test]
fn it_should_record_a_finding_outcome_naming_its_finding() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "r15");
    finding_repository(&dir, &[finding("F3", FindingStatus::Left)]);
    let command = Command::Comment {
        task: task(),
        comment: "r15".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "finding".to_string(),
            note: "behaviour change, left to a person".to_string(),
            reply: None,
            finding: Some("F3".to_string()),
            question: None,
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Finding,
            note: "behaviour change, left to a person".to_string(),
            finding: Some(FindingId::new("F3").unwrap()),
            question: None,
            follow_up: None,
            reply: None,
            at: now(),
        }),
        ..waiting_comment("r15")
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_fail_to_record_a_question_outcome_without_its_question() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(
        &here(&dir),
        comment_command("c7", "question", "which format?"),
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "a question outcome needs --question <id>"
        ))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("c7")])
    );
}

#[test]
fn it_should_list_the_comments_of_a_task_without_the_factory_s_replies() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    let comments = FileCommentRepository::new(dir.paths());
    let reply = ReviewComment::posted_by_factory(
        CommentId::new("r901").unwrap(),
        CommentAuthor {
            login: "factory".to_string(),
            bot: true,
        },
        "Renamed.".to_string(),
        now(),
    );
    comments
        .insert(&slug(), &answered_comment("r12", 1))
        .unwrap();
    comments.insert(&slug(), &reply).unwrap();

    let response = api(&dir).query(&here(&dir), Query::Comments { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Comments(CommentListView {
            slug: "add-due-dates".to_string(),
            waiting: 1,
            comments: vec![
                CommentView::from(waiting_comment("c7")),
                CommentView::from(answered_comment("r12", 1)),
            ],
        }))
    );
}

#[test]
fn it_should_force_the_route_to_human() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open.clone()));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Route {
        task: task(),
        route: "human".to_string(),
        reason: Some("touches billing".to_string()),
    };
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson {
                reason: Some("touches billing".to_string()),
            }],
            set_by_person: true,
            basis: RouteBasis {
                head: FAKE_HEAD.to_string(),
                reports: 0,
                ..RouteBasis::default()
            },
        }),
        ..after(
            task_in(Phase::Review),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person: touches billing"),
        )
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
    assert_eq!(pull_requests.labels(), vec![(open, RouteKind::Human)]);
}

#[test]
fn it_should_set_the_route_back_to_auto_if_no_rule_applies() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::High, &[]));
    let reviewing = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let command = route_command("auto");
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Auto,
            reasons: vec![],
            set_by_person: true,
            basis: RouteBasis {
                head: String::new(),
                reports: 1,
                ..RouteBasis::default()
            },
        }),
        ..after(
            reviewing,
            "route auto",
            Phase::Review,
            Phase::Review,
            Some("set by a person"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_read_the_pull_request_with_the_project_s_bots_to_set_the_route_back_to_auto() {
    let dir = TestFactoryDir::new();
    let mut config = merging_alone(AutoMerge::High, &[]);
    config.review.bots = vec!["coderabbit".to_string()];
    config_repository(&dir, &config);
    let reviewing = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    task_repository(&dir, &[reviewing]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        some_review(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    api.execute(&here(&dir), route_command("auto")).unwrap();

    assert_eq!(
        pull_requests.review_bots(),
        vec![vec!["coderabbit".to_string()]]
    );
}

#[test]
fn it_should_force_the_route_to_human_on_the_risks_reported_so_far() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let reviewing = Task {
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson { reason: None }],
            set_by_person: true,
            basis: RouteBasis {
                head: String::new(),
                reports: 1,
                ..RouteBasis::default()
            },
        }),
        ..after(
            reviewing,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person"),
        )
    };

    let response = api(&dir).execute(&here(&dir), route_command("human"));

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_if_a_hard_rule_applies() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::High, &["migrations/**"]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));
    let review = PullRequestReview {
        files: vec![
            "migrations/0042_due_dates.sql".to_string(),
            "src/todo.rs".to_string(),
        ],
        ..some_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(&slug(), review));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: touches migrations/0042_due_dates.sql (migrations/**)"
        ))
    );
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![forced], vec![])
    );
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_above_the_project_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::Never, &[]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));

    let response = api(&dir).execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: auto_merge is never"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![forced]);
}

#[test]
fn it_should_fail_to_set_the_route_to_auto_for_a_complexity_above_the_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &merging_alone(AutoMerge::Low, &[]));
    let forced = Task {
        route: Some(forced_by_a_person()),
        reported_risks: vec![reported_risk(Complexity::Medium)],
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&forced));

    let response = api(&dir).execute(&here(&dir), route_command("auto"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::HumanRouteRequired,
            "the route stays human: complexity medium is above auto_merge = low"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![forced]);
}

#[test]
fn it_should_keep_the_reasons_of_a_human_route_a_person_forces() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let checked = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis::default(),
        }),
        ..task_in(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&checked));
    let command = Command::Route {
        task: task(),
        route: "human".to_string(),
        reason: Some("touches billing".to_string()),
    };
    let expected = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
                RouteReason::ForcedByPerson {
                    reason: Some("touches billing".to_string()),
                },
            ],
            set_by_person: true,
            basis: RouteBasis::default(),
        }),
        ..after(
            checked,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("human check 'coverage' failed; forced by a person: touches billing"),
        )
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(response, Ok(Reply::Task(TaskView::from(expected.clone()))));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_questions() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    question_repository(&dir, &[question("Q1", QuestionStatus::Open)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("2 question(s)"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Questions
        })
    );
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_findings() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    question_repository(&dir, &[question("Q1", QuestionStatus::Answered)]);
    finding_repository(&dir, &[finding("F1", FindingStatus::NeedsDecision)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("1 finding(s) need a decision"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Findings
        })
    );
}

#[test]
fn it_should_record_that_a_needs_human_report_waits_on_something_else() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Verification)]);
    finding_repository(&dir, &[finding("F1", FindingStatus::ToFix)]);

    let _ = api(&dir).execute(&here(&dir), needs_human("CI check 'lint' is red"));

    assert_eq!(
        latest_details(&tasks),
        Some(HistoryDetails::Waiting {
            on: WaitingOn::Other
        })
    );
}

fn needs_human(reason: &str) -> Command {
    Command::Report {
        task: task(),
        outcome: "needs-human".to_string(),
        reason: Some(reason.to_string()),
        risk: RiskInput::default(),
    }
}

fn latest_details(tasks: &Arc<FileTaskRepository>) -> Option<HistoryDetails> {
    tasks.list().unwrap()[0].history.last().unwrap().details
}

#[test]
fn it_should_fail_to_report_needs_human_in_review() {
    let dir = TestFactoryDir::new();
    let tasks = task_repository(&dir, &[task_in(Phase::Review)]);
    let command = Command::Report {
        task: task(),
        outcome: "needs-human".to_string(),
        reason: Some("which format?".to_string()),
        risk: RiskInput::default(),
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidOutcome,
            "outcome 'needs-human' is not valid in review"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Review)]);
}

#[test]
fn it_should_record_a_question_outcome_naming_its_question() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");
    question_repository(
        &dir,
        &[Question {
            phase: Phase::Revise,
            ..question("Q1", QuestionStatus::Open)
        }],
    );
    let command = Command::Comment {
        task: task(),
        comment: "c7".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "question".to_string(),
            note: "asked which format".to_string(),
            reply: None,
            finding: None,
            question: Some("Q1".to_string()),
        },
    };
    let answered = ReviewComment {
        outcome: Some(CommentOutcome {
            kind: CommentOutcomeKind::Question,
            note: "asked which format".to_string(),
            finding: None,
            question: Some(QuestionId::new("Q1").unwrap()),
            follow_up: None,
            reply: None,
            at: now(),
        }),
        ..waiting_comment("c7")
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Ok(Reply::Comment(CommentView::from(answered.clone())))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![answered]
    );
}

#[test]
fn it_should_fail_to_record_a_finding_outcome_naming_an_unknown_finding() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r15");
    finding_repository(&dir, &[finding("F3", FindingStatus::Left)]);
    let command = Command::Comment {
        task: task(),
        comment: "r15".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "finding".to_string(),
            note: "behaviour change, left to a person".to_string(),
            reply: None,
            finding: Some("F9".to_string()),
            question: None,
        },
    };

    let response = api(&dir).execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::FindingNotFound,
            "finding 'F9' not found"
        ))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("r15")])
    );
}

#[test]
fn it_should_post_an_approve_comment() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let reviewing = task_in(Phase::Review);
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        some_review(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Approve { task: task() });

    assert_eq!(response, Ok(Reply::Task(TaskView::from(reviewing.clone()))));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.comments()),
        (vec![reviewing], vec!["/approve".to_string()])
    );
}

#[test]
fn it_should_fail_to_approve_a_task_outside_review() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Revise)]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        some_review(),
    ));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Approve { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot approve a task in revise"
        ))
    );
    assert_eq!(pull_requests.comments(), Vec::<String>::new());
}

#[test]
fn it_should_fail_to_record_an_outcome_for_an_unknown_comment() {
    let dir = TestFactoryDir::new();
    revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(&here(&dir), comment_command("r99", "done", "renamed"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::CommentNotFound,
            "comment 'r99' not found"
        ))
    );
}

#[test]
fn it_should_fail_to_record_a_comment_outcome_outside_revise() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Review)]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &waiting_comment("c7"))
        .unwrap();

    let response = api(&dir).execute(&here(&dir), comment_command("c7", "done", "renamed"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot comment a task in review"
        ))
    );
    assert_eq!(
        FileCommentRepository::new(dir.paths())
            .list(&slug())
            .unwrap(),
        vec![waiting_comment("c7")]
    );
}

#[test]
fn it_should_record_nothing_if_the_reply_cannot_be_posted() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r12");
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let api = api_over(
        &dir,
        Ports {
            pull_requests: Arc::new(
                FakePullRequestRepository::with(&slug(), open).failing_reply("gh is down"),
            ),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "done".to_string(),
            note: "renamed".to_string(),
            reply: Some("Renamed.".to_string()),
            finding: None,
            question: None,
        },
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        response,
        Err(ApiError::new(ErrorCode::Internal, "gh is down"))
    );
    assert_eq!(
        (
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (vec![revising], vec![waiting_comment("r12")])
    );
}

#[test]
fn it_should_post_no_reply_if_the_follow_up_cannot_be_named_after_the_note() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "r12");
    let open = PullRequest {
        url: "https://example.test/pr/1".to_string(),
        state: PullRequestState::Open,
        head: FAKE_HEAD.to_string(),
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with(&slug(), open));
    let api = api_over(
        &dir,
        Ports {
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let command = Command::Comment {
        task: task(),
        comment: "r12".to_string(),
        outcome: CommentOutcomeInput {
            outcome: "follow-up".to_string(),
            note: "123 !!!".to_string(),
            reply: Some("Left for later.".to_string()),
            finding: None,
            question: None,
        },
    };

    let response = api.execute(&here(&dir), command);

    assert_eq!(
        (
            response,
            pull_requests.replies(),
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (
            Err(ApiError::new(
                ErrorCode::InvalidInput,
                "cannot derive a slug from '123 !!!'; pass --slug"
            )),
            vec![],
            vec![revising],
            vec![waiting_comment("r12")]
        )
    );
}

#[test]
fn it_should_refuse_a_comment_outcome_with_a_blank_note() {
    let dir = TestFactoryDir::new();
    let revising = revising_with_waiting(&dir, "c7");

    let response = api(&dir).execute(&here(&dir), comment_command("c7", "done", "  "));

    assert_eq!(
        (
            response,
            FileTaskRepository::new(dir.paths()).list().unwrap(),
            FileCommentRepository::new(dir.paths())
                .list(&slug())
                .unwrap()
        ),
        (
            Err(ApiError::new(
                ErrorCode::InvalidInput,
                "a comment outcome needs a note that is not blank"
            )),
            vec![revising],
            vec![waiting_comment("c7")]
        )
    );
}

#[test]
fn it_should_fail_work_pushed_if_the_head_is_not_on_the_pull_request() {
    let response = revise_gate("3f2a1c0d9e8f", &[]);

    assert_eq!(
        response,
        Ok(revise_gate_view(
            failing(
                "work pushed",
                "0a1b2c3 is not pushed: the pull request is at 3f2a1c0"
            ),
            check("comments answered", "no comments this round"),
        ))
    );
}

#[test]
fn it_should_fail_comments_answered_while_a_comment_of_the_round_waits() {
    let waiting = ReviewComment {
        outcome: None,
        ..answered_comment("c7", 1)
    };

    let response = revise_gate(FAKE_HEAD, &[answered_comment("r12", 1), waiting]);

    assert_eq!(
        response,
        Ok(revise_gate_view(
            check("work pushed", "0a1b2c3 pushed"),
            failing("comments answered", "unanswered: c7"),
        ))
    );
}

#[test]
fn it_should_show_the_instructions_of_the_phase() {
    let dir = TestFactoryDir::new();
    let building = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[building]);

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    assert_eq!(
        response
            .and_then(InstructionsView::try_from)
            .map(|view| view
                .instructions
                .lines()
                .skip(2)
                .take(4)
                .collect::<Vec<_>>()
                .join("\n")),
        Ok(
            "Task: add-due-dates\nWorktree: /worktrees/add-due-dates\n\n# Factory: building"
                .to_string()
        )
    );
}

#[test]
fn it_should_give_the_revise_round_s_reasons_and_comments_in_the_instructions() {
    let dir = TestFactoryDir::new();
    let revising = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        revise_rounds: 2,
        revise_round: 2,
        revise_reasons: vec![ReviseReason::Ci, ReviseReason::Comments],
        ..task_in(Phase::Revise)
    };
    task_repository(&dir, &[revising]);
    let comments = FileCommentRepository::new(dir.paths());
    let of_this_round = ReviewComment {
        author: CommentAuthor {
            login: "alice".to_string(),
            bot: false,
        },
        path: Some("src/todo.rs".to_string()),
        line: Some(42),
        body: "rename this".to_string(),
        ..waiting_comment("r12")
    };
    let factory_reply = ReviewComment {
        from_factory: true,
        round: Some(2),
        ..answered_comment("r13", 2)
    };
    [
        answered_comment("c7", 1),
        ReviewComment {
            round: Some(2),
            ..of_this_round
        },
        factory_reply,
    ]
    .iter()
    .for_each(|comment| comments.insert(&slug(), comment).unwrap());

    let response = api(&dir).query(&here(&dir), Query::Instructions { task: task() });

    assert_eq!(
        response
            .and_then(InstructionsView::try_from)
            .map(|view| view
                .instructions
                .lines()
                .skip(2)
                .take(9)
                .collect::<Vec<_>>()
                .join("\n")),
        Ok([
            "Task: add-due-dates",
            "Worktree: /worktrees/add-due-dates",
            "",
            "Revise round 2: ci, comments",
            "",
            "r12 · alice (person) · src/todo.rs:42",
            "rename this",
            "",
            "# Factory: revise",
        ]
        .join("\n"))
    );
}

#[test]
fn it_should_list_the_questions_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let asked = [
        question("Q1", QuestionStatus::Defaulted),
        question("Q2", QuestionStatus::Open),
    ];
    question_repository(&dir, &asked);
    let [_, open] = asked.clone();

    let all = api(&dir).query(
        &here(&dir),
        Query::QuestionList {
            task: task(),
            open: false,
        },
    );
    let only_open = api(&dir).query(
        &here(&dir),
        Query::QuestionList {
            task: task(),
            open: true,
        },
    );

    assert_eq!(
        (all, only_open),
        (
            Ok(Reply::Questions(QuestionListView::new(
                &slug(),
                asked.to_vec()
            ))),
            Ok(Reply::Questions(QuestionListView {
                slug: "add-due-dates".to_string(),
                open: 1,
                questions: vec![QuestionView::from(open)],
            }))
        )
    );
}

#[test]
fn it_should_list_the_findings_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Verification)]);
    let found = vec![finding("F1", FindingStatus::NeedsDecision)];
    finding_repository(&dir, &found);

    let listed = api(&dir).query(
        &here(&dir),
        Query::FindingList {
            task: task(),
            markdown: false,
        },
    );
    let report = api(&dir).query(
        &here(&dir),
        Query::FindingList {
            task: task(),
            markdown: true,
        },
    );

    assert_eq!(
        (listed, report),
        (
            Ok(Reply::Findings(FindingListView::new(
                &slug(),
                found.clone()
            ))),
            Ok(Reply::Findings(
                FindingListView::new(&slug(), found).as_markdown()
            ))
        )
    );
}

#[test]
fn it_should_act_on_the_project_named_from_any_directory() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    save(home.path(), "todo-cli", &[some_task()]);

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("todo-cli"),
        Query::List { waiting: false },
    );

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![idle(some_task())])))
    );
}

#[test]
fn it_should_fail_if_the_project_named_is_unknown() {
    let home = tempfile::tempdir().unwrap();
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");

    let response = outside(home.path()).query(
        &nowhere(home.path()).named("api"),
        Query::List { waiting: false },
    );

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotFound,
            "project 'api' not found; `factory projects` lists the projects the factory is set up for"
        ))
    );
}

#[test]
fn it_should_fail_outside_a_repository_if_no_project_is_named() {
    let home = tempfile::tempdir().unwrap();

    let query = outside(home.path()).query(&nowhere(home.path()), Query::List { waiting: false });
    let command = outside(home.path()).execute(&nowhere(home.path()), Command::Init);

    let refusal = ApiError::new(
        ErrorCode::NotInRepository,
        format!(
            "not inside a git repository: {}; pass --project <name> (see `factory projects`) or cd into a repository",
            home.path().display()
        ),
    );
    assert_eq!((query, command), (Err(refusal.clone()), Err(refusal)));
}

#[test]
fn it_should_show_the_files_of_a_plan() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(plan.join("specs")).unwrap();
    std::fs::write(plan.join("proposal.md"), "# Why\n").unwrap();
    std::fs::write(plan.join("specs/due.md"), "# What\n").unwrap();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            ..some_config()
        },
    );
    task_repository(
        &dir,
        &[Task {
            worktree_path: Some(worktree.display().to_string()),
            ..task_in(Phase::Planning)
        }],
    );

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![
                PlanFileView {
                    path: "proposal.md".to_string(),
                    content: "# Why\n".to_string(),
                },
                PlanFileView {
                    path: "specs/due.md".to_string(),
                    content: "# What\n".to_string(),
                },
            ],
        }))
    );
}

#[cfg(unix)]
#[test]
fn it_should_show_no_plan_files_if_the_plan_path_leaves_the_worktree() {
    let dir = TestFactoryDir::new();
    let outside = tempfile::tempdir().unwrap();
    let worktree = dir.paths().root().join("worktree");
    std::fs::create_dir_all(&worktree).unwrap();
    std::fs::create_dir_all(outside.path().join("changes/add-due-dates")).unwrap();
    std::fs::write(
        outside.path().join("changes/add-due-dates/secret"),
        "secret\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.path(), worktree.join("openspec")).unwrap();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig {
                plan: Some("openspec/changes/{task}".to_string()),
                ..PhaseConfig::default()
            },
            ..some_config()
        },
    );
    task_repository(
        &dir,
        &[Task {
            worktree_path: Some(worktree.display().to_string()),
            ..task_in(Phase::Planning)
        }],
    );

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![],
        }))
    );
}

#[test]
fn it_should_show_no_plan_files_if_the_task_has_no_worktree() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), Query::Plan { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Plan(PlanView {
            slug: "add-due-dates".to_string(),
            files: vec![],
        }))
    );
}

#[test]
fn it_should_show_the_build_progress_of_a_building_task() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        listed(TaskView {
            plan_progress: Some(PlanProgressView { done: 2, total: 5 }),
            ..TaskView::from(idle(building))
        })
    );
}

#[test]
fn it_should_show_the_build_progress_on_the_board() {
    let home = tempfile::tempdir().unwrap();
    let worktree = home.path().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    initialise_project(home.path(), "todo-cli", "/code/todo-cli");
    declare_plan_folder(&home.path().join("todo-cli"));
    let building = in_its_worktree(&worktree, Phase::Building);
    save(home.path(), "todo-cli", std::slice::from_ref(&building));

    let response =
        outside(home.path()).query(&nowhere(home.path()), Query::ListAll { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Board(ProjectBoardListView {
            projects: vec![ProjectBoardView {
                name: "todo-cli".to_string(),
                repository: "/code/todo-cli".to_string(),
                readiness: without_playbooks(),
                tasks: vec![TaskView {
                    plan_progress: Some(PlanProgressView { done: 2, total: 5 }),
                    ..TaskView::from(idle(building))
                }],
                error: None,
            }],
            waiting_only: false,
        }))
    );
}

#[test]
fn it_should_show_no_build_progress_if_the_task_is_not_building() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    write_task_list(&worktree, TASK_LIST_2_OF_5);
    config_repository(&dir, &with_plan_folder());
    let approved = in_its_worktree(&worktree, Phase::ReadyToBuild);
    task_repository(&dir, std::slice::from_ref(&approved));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(approved))));
}

#[test]
fn it_should_show_no_build_progress_if_the_plan_has_no_task_list() {
    let dir = TestFactoryDir::new();
    let worktree = dir.paths().root().join("worktree");
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(&plan).unwrap();
    std::fs::write(plan.join("proposal.md"), "- [x] not a task list\n").unwrap();
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(building))));
}

#[cfg(unix)]
#[test]
fn it_should_show_no_build_progress_if_the_task_list_leaves_the_worktree() {
    let dir = TestFactoryDir::new();
    let outside = tempfile::tempdir().unwrap();
    let worktree = dir.paths().root().join("worktree");
    std::fs::create_dir_all(&worktree).unwrap();
    write_task_list(outside.path(), TASK_LIST_2_OF_5);
    std::os::unix::fs::symlink(outside.path().join("openspec"), worktree.join("openspec")).unwrap();
    config_repository(&dir, &with_plan_folder());
    let building = in_its_worktree(&worktree, Phase::Building);
    task_repository(&dir, std::slice::from_ref(&building));

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(response, listed(TaskView::from(idle(building))));
}

#[test]
fn it_should_list_the_logs_of_a_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n{}\n");

    let response = api(&dir).query(&here(&dir), Query::Logs { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Logs(LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![
                LogSummaryView {
                    name: "20260101T000000Z-planning.jsonl".to_string(),
                    bytes: 6,
                },
                LogSummaryView {
                    name: "20260101T000100Z-building.jsonl".to_string(),
                    bytes: 3,
                },
            ],
        }))
    );
}

#[test]
fn it_should_list_logs_in_the_order_their_sessions_started() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-10.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Logs { task: task() });

    let summary = |name: &str| LogSummaryView {
        name: name.to_string(),
        bytes: 3,
    };
    assert_eq!(
        response,
        Ok(Reply::Logs(LogListView {
            slug: "add-due-dates".to_string(),
            logs: vec![
                summary("20260101T000000Z-building.jsonl"),
                summary("20260101T000000Z-building-2.jsonl"),
                summary("20260101T000000Z-building-10.jsonl"),
            ],
        }))
    );
}

#[test]
fn it_should_show_a_log() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000100Z-building.jsonl",
        "{\"type\":\"result\"}\n",
    );
    let query = Query::Log {
        task: task(),
        name: "20260101T000100Z-building.jsonl".to_string(),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::Log(LogView {
            name: "20260101T000100Z-building.jsonl".to_string(),
            content: "{\"type\":\"result\"}\n".to_string(),
        }))
    );
}

#[test]
fn it_should_fail_to_show_a_log_that_is_not_the_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::Log {
        task: task(),
        name: "../task.json".to_string(),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "log '../task.json' not found for task 'add-due-dates'"
        ))
    );
}

#[test]
fn it_should_follow_the_log_of_the_session_at_work() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    let live = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-planning.jsonl");
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(PROJECT, SLUG, &live));
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir)
        .supervised_by(supervisor)
        .query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Live { log: live }))
    );
}

#[test]
fn it_should_follow_the_newest_log_if_no_session_is_at_work() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-10.jsonl", "{\"n\":10}\n");
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{\"n\":2}\n");
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Ended(LogView {
            name: "20260101T000000Z-building-10.jsonl".to_string(),
            content: "{\"n\":10}\n".to_string(),
        })))
    );
}

#[test]
fn it_should_follow_the_log_named_whole_if_its_session_ended() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n{}\n");
    let live = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000100Z-building.jsonl");
    let supervisor = Arc::new(InMemoryAgentSupervisor::at_work(PROJECT, SLUG, live));
    let query = Query::FollowedLog {
        task: task(),
        name: Some("20260101T000000Z-planning.jsonl".to_string()),
    };

    let response = api(&dir)
        .supervised_by(supervisor)
        .query(&here(&dir), query);

    assert_eq!(
        response,
        Ok(Reply::FollowedLog(FollowedLogView::Ended(LogView {
            name: "20260101T000000Z-planning.jsonl".to_string(),
            content: "{}\n".to_string(),
        })))
    );
}

#[test]
fn it_should_fail_to_follow_a_log_that_is_not_the_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::FollowedLog {
        task: task(),
        name: Some("../task.json".to_string()),
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "log '../task.json' not found for task 'add-due-dates'"
        ))
    );
}

#[test]
fn it_should_fail_to_follow_a_log_if_the_task_has_none() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let query = Query::FollowedLog {
        task: task(),
        name: None,
    };

    let response = api(&dir).query(&here(&dir), query);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::LogNotFound,
            "task 'add-due-dates' has no log to follow"
        ))
    );
}

#[test]
fn it_should_show_the_history_of_a_task_as_its_timeline() {
    let dir = TestFactoryDir::new();
    let planned = after(
        some_task(),
        "started",
        Phase::Backlog,
        Phase::Planning,
        None,
    );
    task_repository(&dir, &[planned]);

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                history("started", "backlog", "planning", None),
            ],
        }))
    );
}

#[test]
fn it_should_fail_the_timeline_of_a_missing_task() {
    let dir = TestFactoryDir::new();

    let response = api(&dir).query(
        &here(&dir),
        Query::Timeline {
            task: "ghost".to_string(),
        },
    );

    assert_eq!(
        response,
        Err(ApiError::new(ErrorCode::NotFound, "task 'ghost' not found"))
    );
}

#[test]
fn it_should_log_a_refused_run_without_changing_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[task_in(Phase::Planning)]);
    let api = api_over(&dir, Ports::fake(an_hour_later(), dir.playbooks_dir()));

    let run = run(&api, &dir);
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        run,
        Err(ApiError::new(ErrorCode::ProjectNotReady, NOT_READY))
    );
    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                TimelineEntryView::RunFailed {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    message: NOT_READY.to_string(),
                },
            ],
        }))
    );
    assert_eq!(tasks.list().unwrap(), vec![task_in(Phase::Planning)]);
}

#[test]
fn it_should_log_nothing_when_the_task_is_already_running() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let api = api(&dir);
    let _running = TaskLocks::new(dir.paths())
        .try_acquire_run(&slug())
        .unwrap();

    let run = run(&api, &dir);
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        run,
        Err(ApiError::new(
            ErrorCode::AlreadyRunning,
            "an agent is already running task 'add-due-dates'"
        ))
    );
    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![history("created", "backlog", "backlog", None)],
        }))
    );
}

#[test]
fn it_should_run_every_phase_until_the_pull_request_is_open() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let reviews = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        PullRequestReview {
            checks: ChecksState::Pending,
            ..some_review()
        },
    ));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews.clone())
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );
    let verified = passed(built.clone(), Phase::Verification, Phase::Publishing);
    let published = Task {
        pull_request_url: Some(PULL_REQUEST.to_string()),
        ..passed(verified.clone(), Phase::Publishing, Phase::Review)
    };
    let watched = Task {
        waiting_for: Some(ReviewWait::Checks),
        pull_request_status: Some(PullRequestStatus::of(&PullRequestReview {
            checks: ChecksState::Pending,
            ..some_review()
        })),
        ..published.clone().with_route(never_merges_alone(), now())
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Building, AgentExit::Completed, &built),
                phase_run(&dir, Phase::Verification, AgentExit::Completed, &verified),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &published),
            ],
            task: watched.clone(),
        })
    );
    assert_eq!(
        (tasks.list().unwrap(), reviews.labels()),
        (
            vec![watched],
            vec![(some_review().pull_request, RouteKind::Human)]
        )
    );
    assert_eq!(
        started(&agents),
        vec![
            session(&dir, Phase::Building),
            session(&dir, Phase::Verification),
            session(&dir, Phase::Publishing),
        ]
    );
}

#[test]
fn it_should_watch_a_task_in_review_and_run_its_revise_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let reviewing = Task {
        pull_request_url: Some(PULL_REQUEST.to_string()),
        route: Some(auto_route()),
        ..in_worktree(Phase::Review)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reviewing));
    let reviews = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        PullRequestReview {
            comments: vec![alices_comment("r12")],
            ..some_review()
        },
    ));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![revises(
        &dir,
        tasks.clone(),
        reviews.clone(),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews)
        },
    );

    let response = run(&api, &dir).map(|run| {
        let phases: Vec<(Phase, Option<AgentExit>)> = run
            .phases
            .iter()
            .map(|phase| (phase.phase, phase.exit))
            .collect();
        (phases, run.task.phase, events_since(&reviewing, &run.task))
    });

    assert_eq!(
        response,
        Ok((
            vec![(Phase::Revise, Some(AgentExit::Completed))],
            Phase::Closed,
            [
                "revise",
                "agent started",
                "reported done",
                "done",
                "merged outside"
            ]
            .map(String::from)
            .to_vec(),
        ))
    );
    assert_eq!(
        (tasks.list().unwrap()[0].phase, started(&agents)),
        (Phase::Closed, vec![session(&dir, Phase::Revise)])
    );
}

#[test]
fn it_should_stop_a_run_where_a_human_judges_the_plan() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::Done,
        None,
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let planned = passed(
        in_worktree(Phase::Planning),
        Phase::Planning,
        Phase::ReadyToBuild,
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Planning,
                AgentExit::Completed,
                &planned
            )],
            task: planned.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![planned]);
}

#[test]
fn it_should_block_a_task_whose_worktree_is_missing_instead_of_starting_its_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]).without_worktree());
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let blocked = Task {
        blocked: Some("the task's worktree is missing".to_string()),
        ..after(
            in_worktree(Phase::Planning),
            "worktree missing",
            Phase::Planning,
            Phase::Planning,
            None,
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![PhaseRun {
                phase: Phase::Planning,
                exit: None,
                log: None,
                task: blocked.clone(),
            }],
            task: blocked.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![blocked]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_not_block_a_task_cancelled_between_two_phases_whose_worktree_went_with_it() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(CancelledOnceASessionRan {
        agents: InMemoryAgentRunner::with(vec![reports_as_told(
            tasks.clone(),
            Outcome::Done,
            None,
        )]),
        tasks: tasks.clone(),
    });
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );
    let cancelled = built.clone().cancel(now()).unwrap();

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::Completed,
                &built
            )],
            task: built.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![cancelled]);
}

#[test]
fn it_should_stop_a_run_if_the_agent_needs_a_human() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::NeedsHuman,
        Some("2 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let waiting = Task {
        blocked: Some("2 question(s)".to_string()),
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Planning), Phase::Planning),
                "needs-human",
                Phase::Planning,
                Phase::Planning,
                Some("2 question(s)"),
            ),
            HistoryDetails::Waiting {
                on: WaitingOn::Other,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Planning,
                AgentExit::Completed,
                &waiting
            )],
            task: waiting.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
}

#[test]
fn it_should_run_the_phase_again_if_its_gate_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let ports = Ports {
        checks: Arc::new(FakeCheckRunner::failing(&["ci green"])),
        ..at_work(&dir)
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports
        },
    );
    let failed_once = Task {
        failed_gates: 1,
        ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
    };
    let failed_twice = Task {
        failed_gates: 2,
        blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
        ..gate_failed(failed_once.clone(), Phase::Publishing)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
            ],
            task: failed_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
}

#[test]
fn it_should_count_a_gate_the_agent_tried_by_hand_as_its_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let ports = Ports {
        checks: Arc::new(FakeCheckRunner::failing(&["ci green"])),
        ..at_work(&dir)
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
        advances_by_hand(&dir, tasks.clone(), ports.clone()),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..ports
        },
    );
    let failed_once = Task {
        failed_gates: 1,
        ..gate_failed(in_worktree(Phase::Publishing), Phase::Publishing)
    };
    let failed_twice = Task {
        failed_gates: 2,
        blocked: Some("round cap reached in publishing; gate failed: ci green".to_string()),
        ..gate_failed(failed_once.clone(), Phase::Publishing)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_once),
                phase_run(&dir, Phase::Publishing, AgentExit::Completed, &failed_twice),
            ],
            task: failed_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![failed_twice]);
}

#[test]
fn it_should_count_a_round_if_the_agent_reports_nothing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        ends(AgentExit::TimedOut),
        ends(AgentExit::Failed(Some(1))),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let first = session_log(&dir, Phase::Publishing);
    // Both sessions start in the same second: the second's log gets a name of its own.
    let second = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-publishing-2.jsonl");
    let timed_out = format!(
        "the agent ran out of time and was stopped without reporting an outcome; its log is {}",
        first.display()
    );
    let failed = format!(
        "the agent exited with status 1 without reporting an outcome; its log is {}",
        second.display()
    );
    let stalled_once = Task {
        failed_gates: 1,
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Publishing), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&timed_out),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::TimedOut,
            },
        )
    };
    let stalled_twice = Task {
        failed_gates: 2,
        blocked: Some(format!("round cap reached in publishing; {failed}")),
        ..detailed(
            after(
                agent_started(stalled_once.clone(), Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&failed),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::Failed,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![
                phase_run(&dir, Phase::Publishing, AgentExit::TimedOut, &stalled_once),
                PhaseRun {
                    log: Some(second),
                    ..phase_run(
                        &dir,
                        Phase::Publishing,
                        AgentExit::Failed(Some(1)),
                        &stalled_twice,
                    )
                },
            ],
            task: stalled_twice.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
}

#[test]
fn it_should_leave_the_task_as_it_was_if_the_agent_hit_the_usage_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let twice_failed = Task {
        failed_gates: 2,
        ..in_worktree(Phase::Planning)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&twice_failed));
    let limited = AgentExit::UsageLimited(Some(resets_at()));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(limited)]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let unchanged = agent_started(twice_failed, Phase::Planning);

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(&dir, Phase::Planning, limited, &unchanged)],
            task: unchanged.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![unchanged]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Planning)]);
}

#[test]
fn it_should_log_that_the_agent_hit_the_usage_limit() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(
        AgentExit::UsageLimited(Some(resets_at())),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(
        task_log_repository(&dir).list(&slug()).unwrap(),
        vec![TaskLogEntry {
            at: now(),
            phase: Phase::Planning,
            event: TaskLogEvent::SessionEnded {
                log: "20260101T000000Z-planning.jsonl".to_string(),
                ended: "the agent hit the Claude usage limit, which resets at \
                        2026-12-04T19:30:00Z"
                    .to_string(),
                seconds: 0,
            },
        }]
    );
}

#[test]
fn it_should_end_the_run_if_the_agent_hit_the_usage_limit_after_reporting() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let reports_then_hits_the_limit: AgentScript = {
        let tasks = tasks.clone();
        Box::new(move |session| {
            outcome_reporter(&tasks, clock())
                .report(&session.slug, Outcome::Done, None, None)
                .unwrap();
            AgentExit::UsageLimited(None)
        })
    };
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_then_hits_the_limit]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let built = passed(
        in_worktree(Phase::Building),
        Phase::Building,
        Phase::Verification,
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::UsageLimited(None),
                &built
            )],
            task: built.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![built]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
}

#[test]
fn it_should_drop_the_comment_of_an_earlier_resume_if_the_agent_stalls_past_the_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let stalled_once = Task {
        failed_gates: 1,
        comment: Some("keep it small".to_string()),
        ..in_worktree(Phase::Publishing)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&stalled_once));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
        Some(1),
    ))]));
    let api = api_over(
        &dir,
        Ports {
            agents,
            ..at_work(&dir)
        },
    );
    let log = session_log(&dir, Phase::Publishing).display().to_string();
    let failed =
        format!("the agent exited with status 1 without reporting an outcome; its log is {log}");
    let stalled_twice = Task {
        failed_gates: 2,
        comment: None,
        blocked: Some(format!("round cap reached in publishing; {failed}")),
        ..detailed(
            after(
                agent_started(stalled_once, Phase::Publishing),
                "agent stalled",
                Phase::Publishing,
                Phase::Publishing,
                Some(&failed),
            ),
            HistoryDetails::AgentStalled {
                exit: StallExit::Failed,
            },
        )
    };

    run(&api, &dir).unwrap();

    assert_eq!(tasks.list().unwrap(), vec![stalled_twice]);
}

#[test]
fn it_should_refuse_to_run_when_an_earlier_phase_has_no_playbook() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::default(),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: no playbook declared for planning; set \
             `playbook` under [planning] in the config"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_check_the_project_is_ready_before_a_revise_agent_a_watch_asked_for() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::default(),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    task_repository(
        &dir,
        &[Task {
            pull_request_url: Some(PULL_REQUEST.to_string()),
            route: Some(auto_route()),
            ..in_worktree(Phase::Review)
        }],
    );
    let reviews = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        PullRequestReview {
            comments: vec![alices_comment("r12")],
            ..some_review()
        },
    ));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..watching(&dir, reviews)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: no playbook declared for planning; set \
             `playbook` under [planning] in the config"
        ))
    );
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_run_a_phase_with_set_playbooks() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            planning: PhaseConfig::with_playbook("typescript/plan"),
            building: PhaseConfig::with_playbook("typescript/build"),
            verification: PhaseConfig::with_playbook("typescript/audit"),
            publishing: PhaseConfig::with_playbook("typescript/publish"),
            ..ci_checked()
        },
    );
    playbook_repository(
        &dir,
        &[
            playbook(&dir, "typescript/plan", Phase::Planning),
            playbook(&dir, "typescript/build", Phase::Building),
            playbook(&dir, "typescript/audit", Phase::Verification),
            playbook(&dir, "typescript/publish", Phase::Publishing),
            playbook(&dir, "pr-revise", Phase::Revise),
        ],
    );
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks.clone(),
        Outcome::NeedsHuman,
        Some("1 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let waiting = Task {
        blocked: Some("1 question(s)".to_string()),
        ..detailed(
            after(
                agent_started(in_worktree(Phase::Building), Phase::Building),
                "needs-human",
                Phase::Building,
                Phase::Building,
                Some("1 question(s)"),
            ),
            HistoryDetails::Waiting {
                on: WaitingOn::Other,
            },
        )
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![phase_run(
                &dir,
                Phase::Building,
                AgentExit::Completed,
                &waiting
            )],
            task: waiting.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![waiting]);
    assert_eq!(started(&agents), vec![session(&dir, Phase::Building)]);
}

#[test]
fn it_should_log_a_session_to_its_own_file_when_one_started_in_the_same_second() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks,
        Outcome::NeedsHuman,
        Some("2 question(s)"),
    )]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    std::fs::create_dir_all(dir.paths().agent_logs_dir(&slug())).unwrap();
    std::fs::write(session_log(&dir, Phase::Planning), "an earlier session\n").unwrap();

    let response = run(&api, &dir).map(|run| run.phases[0].log.clone());

    let second = dir
        .paths()
        .agent_logs_dir(&slug())
        .join("20260101T000000Z-planning-2.jsonl");
    let (phase, worktree, task_dir, tools, timeout, _) = session(&dir, Phase::Planning);
    assert_eq!(response, Ok(Some(second.clone())));
    assert_eq!(
        started(&agents),
        vec![(phase, worktree, task_dir, tools, timeout, second)]
    );
}

#[test]
fn it_should_act_on_a_report_nobody_acted_on_without_starting_an_agent() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let reported = Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..reported_in(Phase::Publishing, Outcome::Done, None)
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&reported));
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );
    let published = Task {
        phase: Phase::Review,
        reported: None,
        pull_request_url: Some(PULL_REQUEST.to_string()),
        ..after(reported, "done", Phase::Publishing, Phase::Review, None)
    };

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![PhaseRun {
                phase: Phase::Publishing,
                exit: None,
                log: None,
                task: published.clone(),
            }],
            task: published.clone(),
        })
    );
    assert_eq!(tasks.list().unwrap(), vec![published]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_run_nothing_if_the_next_move_is_not_an_agents() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::ReadyToBuild)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Ok(TaskRun {
            phases: vec![],
            task: in_worktree(Phase::ReadyToBuild),
        })
    );
    assert_eq!(
        tasks.list().unwrap(),
        vec![in_worktree(Phase::ReadyToBuild)]
    );
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_fail_to_run_a_missing_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &ci_checked());
    playbooks_for_every_phase(&dir);
    task_repository(&dir, &[]);

    let response = run(&api(&dir), &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}

#[test]
fn it_should_start_every_agent_with_the_shared_settings_without_phase_tables() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        agent: AgentConfig {
            model: Some("opus".to_string()),
            ..AgentConfig::default()
        },
        ..ci_checked()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
    assert_eq!(
        settings_of(&agents),
        vec![
            (Phase::Building, shared.clone()),
            (Phase::Verification, shared.clone()),
            (Phase::Publishing, shared),
        ]
    );
}

#[test]
fn it_should_start_each_phases_agent_with_its_own_settings() {
    let dir = TestFactoryDir::new();
    let config = FactoryConfig {
        building: PhaseConfig::with_playbook("rust-build").with_agent(PhaseAgentConfig {
            model: Some("sonnet".to_string()),
            effort: Some("medium".to_string()),
            timeout_minutes: Some(90),
            mcp_servers: Some(vec![]),
            ..PhaseAgentConfig::default()
        }),
        agent: AgentConfig {
            model: Some("opus".to_string()),
            ..AgentConfig::default()
        },
        ..ci_checked()
    };
    config_repository(&dir, &config);
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
        reports_as_told(tasks.clone(), Outcome::Done, None),
    ]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    let shared = settings(Some("opus"), None, 60, config.allowed_tools(), None);
    assert_eq!(
        settings_of(&agents),
        vec![
            (
                Phase::Building,
                settings(
                    Some("sonnet"),
                    Some("medium"),
                    90,
                    config.allowed_tools(),
                    Some(vec![])
                )
            ),
            (Phase::Verification, shared.clone()),
            (Phase::Publishing, shared),
        ]
    );
}

#[test]
fn it_should_give_a_session_its_mcp_servers_in_the_order_written() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            publishing: ci_checked().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["b".to_string(), "a".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![reports_as_told(
        tasks,
        Outcome::Done,
        None,
    )]));
    let (a, b) = (mcp_server("a"), mcp_server("b"));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            mcp_servers: Arc::new(FakeMcpServerRepository::with(vec![a.clone(), b.clone()])),
            ..at_work(&dir)
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(
        agents
            .sessions()
            .into_iter()
            .map(|session| (session.phase, session.mcp_servers))
            .collect::<Vec<_>>(),
        vec![(Phase::Publishing, Some(vec![b, a]))]
    );
}

#[test]
fn it_should_fail_to_start_a_session_whose_mcp_server_is_gone_naming_its_table() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            publishing: ci_checked().publishing.with_agent(PhaseAgentConfig {
                mcp_servers: Some(vec!["gone".to_string()]),
                ..PhaseAgentConfig::default()
            }),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Publishing)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            mcp_servers: Arc::new(GoneOnceSeen {
                server: mcp_server("gone"),
                seen: std::sync::atomic::AtomicBool::new(false),
            }),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Internal,
            "MCP server `gone` in `mcp_servers` under [publishing.agent] is not in Claude \
             Code's MCP config; add it with `claude mcp add`, or remove it"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Publishing)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_refuse_to_run_with_a_zero_timeout_in_a_phases_agent_table() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            verification: ci_checked().verification.with_agent(PhaseAgentConfig {
                timeout_minutes: Some(0),
                ..PhaseAgentConfig::default()
            }),
            ..ci_checked()
        },
    );
    playbooks_for_every_phase(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Building)]);
    let agents = Arc::new(InMemoryAgentRunner::with(vec![]));
    let api = api_over(
        &dir,
        Ports {
            agents: agents.clone(),
            ..at_work(&dir)
        },
    );

    let response = run(&api, &dir);

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::ProjectNotReady,
            "project 'repository' is not ready: `timeout_minutes` under \
             [verification.agent] must be at least 1"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![in_worktree(Phase::Building)]);
    assert_eq!(started(&agents), vec![]);
}

#[test]
fn it_should_record_a_sessions_cost_and_time_on_its_task() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Planning)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(300));
        writes_its_log(session);
        std::fs::write(&session.log, result_line(1.04)).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            planning: spent(1_040_000, 300),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_count_a_revise_session_as_review() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Revise)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(120));
        writes_its_log(session);
        std::fs::write(&session.log, result_line(0.50)).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            review: spent(500_000, 120),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_record_time_without_cost_if_the_log_has_no_result() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(60));
        writes_its_log(session);
        std::fs::write(&session.log, "{}\n").unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            building: spent(0, 60),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_record_time_without_cost_if_the_log_cannot_be_read() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let clock = Arc::new(MovingClock::new(now()));
    let moved = clock.clone();
    let agent: AgentScript = Box::new(move |session| {
        moved.advance(chrono::Duration::seconds(60));
        std::fs::create_dir_all(&session.log).unwrap();
        AgentExit::Completed
    });
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![agent])),
            ..Ports::fake(clock, dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    let usage = tasks.list().unwrap()[0].usage;

    assert_eq!(
        usage,
        Some(TaskUsage {
            building: spent(0, 60),
            ..TaskUsage::default()
        })
    );
}

#[test]
fn it_should_leave_usage_to_the_backfill_if_the_task_has_none() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(
        &dir,
        &[Task {
            usage: None,
            ..at_its_last_round(Phase::Building)
        }],
    );
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Completed)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, None);
}

#[test]
fn it_should_start_a_new_task_with_zero_usage() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[]);
    let command = Command::Add {
        description: "Add due dates".to_string(),
        slug: None,
    };

    api(&dir).execute(&here(&dir), command).unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

#[test]
fn it_should_backfill_usage_from_the_logs_of_a_task_stored_without_one() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[unrecorded()]);
    logged_session(
        &dir,
        "20260101T000000Z-planning.jsonl",
        &result_line(1.50),
        Some(300),
    );
    logged_session(
        &dir,
        "20260101T001000Z-planning.jsonl",
        &result_line(2.73),
        Some(420),
    );
    logged_session(
        &dir,
        "20260101T002000Z-revise.jsonl",
        &result_line(0.40),
        Some(60),
    );

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(
        tasks.list().unwrap(),
        vec![Task {
            usage: Some(TaskUsage {
                planning: spent(4_230_000, 720),
                review: spent(400_000, 60),
                ..TaskUsage::default()
            }),
            ..unrecorded()
        }]
    );
}

#[test]
fn it_should_backfill_a_session_without_a_result_or_an_end_at_nothing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[unrecorded()]);
    logged_session(&dir, "20260101T000000Z-building.jsonl", "{}\n", None);

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

#[test]
fn it_should_leave_a_task_with_usage_as_it_is() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let recorded = Task {
        usage: Some(TaskUsage {
            building: spent(7, 8),
            ..TaskUsage::default()
        }),
        ..some_task()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&recorded));
    logged_session(
        &dir,
        "20260101T000000Z-planning.jsonl",
        &result_line(1.50),
        Some(300),
    );

    api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap();

    assert_eq!(tasks.list().unwrap(), vec![recorded]);
}

#[test]
fn it_should_fail_to_backfill_if_a_record_cannot_be_read_after_backfilling_the_others() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let broken = dir.paths().task_file(&TaskSlug::new("a-broken").unwrap());
    std::fs::create_dir_all(broken.parent().unwrap()).unwrap();
    std::fs::write(&broken, "{").unwrap();

    let error = api(&dir)
        .execute(&here(&dir), Command::BackfillUsage)
        .unwrap_err();

    assert!(
        error.message.starts_with("could not parse "),
        "{}",
        error.message
    );
    assert_eq!(tasks.list().unwrap()[0].usage, Some(TaskUsage::default()));
}

#[test]
fn it_should_log_how_a_session_ended() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Failed(
                Some(1),
            ))])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "building".to_string(),
            log: "20260101T010000Z-building.jsonl".to_string(),
            ended: Some("the agent exited with status 1".to_string()),
            seconds: Some(0),
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_show_a_session_once_without_its_agent_started_entry() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Building)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::Completed)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(history_events(response), vec!["created", "agent stalled"]);
}

#[test]
fn it_should_give_a_session_the_outcome_its_agent_reported() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    let tasks = task_repository(&dir, &[in_worktree(Phase::Planning)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![reports(
                tasks,
                Outcome::Done,
            )])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "planning".to_string(),
            log: "20260101T010000Z-planning.jsonl".to_string(),
            ended: Some("the agent ended".to_string()),
            seconds: Some(0),
            outcome: Some("done".to_string()),
            usage: None,
        }]
    );
}

#[test]
fn it_should_give_a_session_no_outcome_when_its_agent_reported_nothing() {
    let dir = TestFactoryDir::new();
    ready_for_agents(&dir);
    task_repository(&dir, &[at_its_last_round(Phase::Verification)]);
    let api = api_over(
        &dir,
        Ports {
            agents: Arc::new(InMemoryAgentRunner::with(vec![ends(AgentExit::TimedOut)])),
            ..Ports::fake(an_hour_later(), dir.playbooks_dir())
        },
    );

    run(&api, &dir).unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: LATER.to_string(),
            phase: "verification".to_string(),
            log: "20260101T010000Z-verification.jsonl".to_string(),
            ended: Some("the agent ran out of time and was stopped".to_string()),
            seconds: Some(0),
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_show_a_session_without_an_end_when_none_is_logged() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![TimelineEntryView::Session {
            at: "2026-01-01T00:01:00+00:00".to_string(),
            phase: "building".to_string(),
            log: "20260101T000100Z-building.jsonl".to_string(),
            ended: None,
            seconds: None,
            outcome: None,
            usage: None,
        }]
    );
}

#[test]
fn it_should_log_a_failed_gate_round_with_every_check() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::failing(&["lint"])));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        gates(response),
        vec![TimelineEntryView::Gate {
            at: LATER.to_string(),
            phase: "building".to_string(),
            passed: false,
            checks: vec![
                check("questions answered", "no questions"),
                check("work committed", "1 commit(s) ahead of main"),
                check("build", "cargo build"),
                check("test", "cargo test"),
                GateCheckView {
                    passed: false,
                    ..check("lint", "`cargo clippy` failed")
                },
            ],
        }]
    );
}

#[test]
fn it_should_carry_history_details_in_the_timeline() {
    let dir = TestFactoryDir::new();
    let stalled = detailed(
        after(
            task_in(Phase::Building),
            "agent stalled",
            Phase::Building,
            Phase::Building,
            Some("the agent exited with status 1"),
        ),
        HistoryDetails::AgentStalled {
            exit: StallExit::Failed,
        },
    );
    task_repository(&dir, &[stalled]);

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let details: Vec<_> = match response {
        Ok(Reply::Timeline(timeline)) => timeline
            .entries
            .into_iter()
            .filter_map(|entry| match entry {
                TimelineEntryView::History { event, details, .. } => Some((event, details)),
                _ => None,
            })
            .collect(),
        other => panic!("not a timeline: {other:?}"),
    };
    assert_eq!(
        details.last(),
        Some(&(
            "agent stalled".to_string(),
            Some(HistoryDetails::AgentStalled {
                exit: StallExit::Failed
            })
        ))
    );
    assert!(
        details[..details.len() - 1]
            .iter()
            .all(|(_, details)| details.is_none())
    );
}

#[test]
fn it_should_log_a_passing_gate_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::passing()));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        gates(response),
        vec![TimelineEntryView::Gate {
            at: LATER.to_string(),
            phase: "planning".to_string(),
            passed: true,
            checks: vec![check("questions answered", "no questions")],
        }]
    );
}

#[test]
fn it_should_log_nothing_for_a_gate_query() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Building, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::failing(&["lint"])));

    api.query(&here(&dir), Query::Gate { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![history("created", "backlog", "backlog", None)],
        }))
    );
}

#[test]
fn it_should_put_the_gate_round_before_its_history_entry() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[reported_in(Phase::Planning, Outcome::Done, None)]);
    let api = api_over(&dir, checking(&dir, FakeCheckRunner::passing()));

    api.execute(&here(&dir), Command::Advance { task: task() })
        .unwrap();
    let response = api.query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Timeline(TimelineView {
            slug: "add-due-dates".to_string(),
            entries: vec![
                history("created", "backlog", "backlog", None),
                TimelineEntryView::Gate {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    passed: true,
                    checks: vec![check("questions answered", "no questions")],
                },
                TimelineEntryView::History {
                    at: LATER.to_string(),
                    phase: "planning".to_string(),
                    event: "done".to_string(),
                    from: "planning".to_string(),
                    to: "ready-to-build".to_string(),
                    note: None,
                    details: None,
                },
            ],
        }))
    );
}

#[test]
fn it_should_list_session_logs_from_the_agents_folder_only() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000100Z-building.jsonl", "{}\n");
    file_in_logs(&dir, "20260101T000000Z-planning.jsonl", "{}\n");
    file_in_logs(&dir, "factory.jsonl", "{}\n");
    let api = api(&dir);

    let logs = api.query(&here(&dir), Query::Logs { task: task() });
    let factory_log = api.query(
        &here(&dir),
        Query::Log {
            task: task(),
            name: "factory.jsonl".to_string(),
        },
    );

    assert_eq!(
        (logs, factory_log),
        (
            Ok(Reply::Logs(LogListView {
                slug: "add-due-dates".to_string(),
                logs: vec![LogSummaryView {
                    name: "20260101T000100Z-building.jsonl".to_string(),
                    bytes: 3,
                }],
            })),
            Err(ApiError::new(
                ErrorCode::LogNotFound,
                "log 'factory.jsonl' not found for task 'add-due-dates'"
            ))
        )
    );
}

#[test]
fn it_should_remove_the_factory_log_with_the_task() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Cancelled)]);
    task_log_repository(&dir)
        .append(
            &slug(),
            &TaskLogEntry {
                at: now(),
                phase: Phase::Planning,
                event: TaskLogEvent::RunFailed {
                    message: "cannot run 'add-due-dates'".to_string(),
                },
            },
        )
        .unwrap();

    api(&dir)
        .execute(&here(&dir), Command::Remove { task: task() })
        .unwrap();

    assert!(!dir.paths().factory_log(&slug()).exists());
}

#[test]
fn it_should_order_sessions_that_started_in_the_same_second() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(&dir, "20260101T000000Z-building-2.jsonl", "{}\n");
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let session = |log: &str| TimelineEntryView::Session {
        at: AT.to_string(),
        phase: "building".to_string(),
        log: log.to_string(),
        ended: None,
        seconds: None,
        outcome: None,
        usage: None,
    };
    assert_eq!(
        sessions(response),
        vec![
            session("20260101T000000Z-building.jsonl"),
            session("20260101T000000Z-building-2.jsonl"),
        ]
    );
}

#[test]
fn it_should_give_each_session_only_the_outcome_reported_during_it() {
    let dir = TestFactoryDir::new();
    let reported = Task {
        history: vec![reported_at(3, Outcome::Done)],
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[reported]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000010Z-building.jsonl", "{}\n");
    session_ended(
        &dir,
        5,
        "20260101T000000Z-building.jsonl",
        "the agent ended",
        5,
    );
    session_ended(
        &dir,
        20,
        "20260101T000010Z-building.jsonl",
        "the agent exited with status 1",
        10,
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![
            TimelineEntryView::Session {
                at: "2026-01-01T00:00:00+00:00".to_string(),
                phase: "building".to_string(),
                log: "20260101T000000Z-building.jsonl".to_string(),
                ended: Some("the agent ended".to_string()),
                seconds: Some(5),
                outcome: Some("done".to_string()),
                usage: None,
            },
            TimelineEntryView::Session {
                at: "2026-01-01T00:00:10+00:00".to_string(),
                phase: "building".to_string(),
                log: "20260101T000010Z-building.jsonl".to_string(),
                ended: Some("the agent exited with status 1".to_string()),
                seconds: Some(10),
                outcome: None,
                usage: None,
            },
        ]
    );
}

#[test]
fn it_should_give_a_session_without_an_end_the_outcome_reported_before_the_next_one() {
    let dir = TestFactoryDir::new();
    let reported = Task {
        history: vec![
            reported_at(5, Outcome::PlanGap),
            reported_at(15, Outcome::Done),
        ],
        ..task_in(Phase::Building)
    };
    task_repository(&dir, &[reported]);
    log_file(&dir, "20260101T000000Z-building.jsonl", "{}\n");
    log_file(&dir, "20260101T000010Z-building.jsonl", "{}\n");

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    let session = |at: &str, log: &str, outcome: &str| TimelineEntryView::Session {
        at: at.to_string(),
        phase: "building".to_string(),
        log: log.to_string(),
        ended: None,
        seconds: None,
        outcome: Some(outcome.to_string()),
        usage: None,
    };
    assert_eq!(
        sessions(response),
        vec![
            session(
                "2026-01-01T00:00:00+00:00",
                "20260101T000000Z-building.jsonl",
                "plan-gap"
            ),
            session(
                "2026-01-01T00:00:10+00:00",
                "20260101T000010Z-building.jsonl",
                "done"
            ),
        ]
    );
}

#[test]
fn it_should_give_a_session_the_usage_its_log_ends_with() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![building_session(Some(SessionUsageView {
            cost_usd: 1_040_000,
            output_tokens: 9982,
            cache_write_tokens: 59690,
        }))]
    );
}

#[test]
fn it_should_give_a_session_no_usage_while_its_log_has_no_result() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{ASSISTANT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_give_a_session_no_usage_when_its_result_line_is_cut_short() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{ASSISTANT_LINE}\n{{\"type\":\"result\",\"total_cost_usd\":1."),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_give_a_session_no_usage_when_its_result_lacks_a_field() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        "{\"type\":\"result\",\"total_cost_usd\":1.04,\"usage\":{\"output_tokens\":9982}}\n",
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(sessions(response), vec![building_session(None)]);
}

#[test]
fn it_should_read_the_usage_of_the_last_result_line() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    let earlier = r#"{"type":"result","total_cost_usd":0.5,"usage":{"output_tokens":10,"cache_creation_input_tokens":20}}"#;
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{earlier}\n{ASSISTANT_LINE}\n{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        sessions(response),
        vec![building_session(Some(SessionUsageView {
            cost_usd: 1_040_000,
            output_tokens: 9982,
            cache_write_tokens: 59690,
        }))]
    );
}

#[test]
fn it_should_print_a_session_line_the_same_with_usage() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), Query::Timeline { task: task() });

    assert_eq!(
        response.unwrap().to_string(),
        "2026-01-01 00:00:00  [building]  session 20260101T000000Z-building.jsonl: no end \
         recorded, reported nothing\n2026-01-01 00:00:00  [backlog]  created\n"
    );
}

#[test]
fn it_should_list_the_activity_of_every_task_newest_first() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            titled(created_at("add-due-dates", 10), "Add due dates"),
            created_at("json-output", 11),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    assert_eq!(
        activity_of(response),
        [
            ("json-output", None, "2026-01-01T11:00:00+00:00"),
            (
                "add-due-dates",
                Some("Add due dates"),
                "2026-01-01T10:00:00+00:00"
            ),
        ]
        .map(|(task, title, at)| (
            task.to_string(),
            title.map(String::from),
            at.to_string()
        ))
    );
}

#[test]
fn it_should_merge_gates_and_failed_runs_into_the_activity() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            titled(created_at("add-due-dates", 10), "Add due dates"),
            created_at("json-output", 11),
        ],
    );
    let logs = task_log_repository(&dir);
    let log = |task: &str, hour: i64, event: TaskLogEvent| {
        logs.append(
            &TaskSlug::new(task).unwrap(),
            &TaskLogEntry {
                at: now() + chrono::Duration::hours(hour),
                phase: Phase::Backlog,
                event,
            },
        )
        .unwrap()
    };
    log(
        "add-due-dates",
        12,
        TaskLogEvent::RunFailed {
            message: "cannot run 'add-due-dates'".to_string(),
        },
    );
    log(
        "json-output",
        13,
        TaskLogEvent::Gate {
            passed: true,
            checks: vec![],
        },
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    let entry = |task: &str, title: Option<&str>, entry: TimelineEntryView| ActivityEntryView {
        task: task.to_string(),
        number: None,
        title: title.map(String::from),
        entry,
    };
    let created = |at: &str| TimelineEntryView::History {
        at: at.to_string(),
        phase: "backlog".to_string(),
        event: "created".to_string(),
        from: "backlog".to_string(),
        to: "backlog".to_string(),
        note: None,
        details: None,
    };
    assert_eq!(
        response,
        Ok(Reply::Activity(ActivityView {
            entries: vec![
                entry(
                    "json-output",
                    None,
                    TimelineEntryView::Gate {
                        at: "2026-01-01T13:00:00+00:00".to_string(),
                        phase: "backlog".to_string(),
                        passed: true,
                        checks: vec![],
                    }
                ),
                entry(
                    "add-due-dates",
                    Some("Add due dates"),
                    TimelineEntryView::RunFailed {
                        at: "2026-01-01T12:00:00+00:00".to_string(),
                        phase: "backlog".to_string(),
                        message: "cannot run 'add-due-dates'".to_string(),
                    }
                ),
                entry("json-output", None, created("2026-01-01T11:00:00+00:00")),
                entry(
                    "add-due-dates",
                    Some("Add due dates"),
                    created("2026-01-01T10:00:00+00:00")
                ),
            ],
        }))
    );
}

#[test]
fn it_should_list_the_activity_older_than_before() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            created_at("add-due-dates", 10),
            created_at("json-output", 11),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(Some("2026-01-01T11:00:00Z"), None));

    assert_eq!(
        activity_of(response)
            .into_iter()
            .map(|(task, ..)| task)
            .collect::<Vec<_>>(),
        ["add-due-dates"]
    );
}

#[test]
fn it_should_list_at_most_limit_activity_entries() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            created_at("add-due-dates", 10),
            created_at("json-output", 11),
            created_at("fix-parser", 12),
        ],
    );

    let response = api(&dir).query(&here(&dir), activity(None, Some(2)));

    assert_eq!(
        activity_of(response)
            .into_iter()
            .map(|(task, ..)| task)
            .collect::<Vec<_>>(),
        ["fix-parser", "json-output"]
    );
}

#[test]
fn it_should_list_sessions_in_the_activity_without_usage() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Building)]);
    log_file(
        &dir,
        "20260101T000000Z-building.jsonl",
        &format!("{RESULT_LINE}\n"),
    );

    let response = api(&dir).query(&here(&dir), activity(None, None));

    let sessions: Vec<TimelineEntryView> = ActivityView::try_from(response.unwrap())
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| entry.entry)
        .filter(|entry| matches!(entry, TimelineEntryView::Session { .. }))
        .collect();
    assert_eq!(sessions, vec![building_session(None)]);
}

#[test]
fn it_should_fail_activity_if_limit_is_out_of_range() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), activity(None, Some(0)));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "limit must be between 1 and 200, not 0"
        ))
    );
}

#[test]
fn it_should_fail_activity_if_before_is_not_a_time() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).query(&here(&dir), activity(Some("yesterday"), None));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "before must be an RFC 3339 time, not 'yesterday'"
        ))
    );
}

#[test]
fn it_should_show_what_a_task_s_branch_changes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[in_worktree(Phase::Building)]);
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::empty().with_changes(
            &slug(),
            BranchChanges {
                files: 2,
                insertions: 4,
                deletions: 1,
            },
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap()).unwrap().changes,
        Some(BranchChangesView {
            files: 2,
            insertions: 4,
            deletions: 1
        })
    );
}

#[test]
fn it_should_show_no_changes_for_a_task_without_a_worktree() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[task_in(Phase::Backlog)]);
    let ports = Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::empty().with_changes(
            &slug(),
            BranchChanges {
                files: 2,
                insertions: 4,
                deletions: 1,
            },
        )),
        ..ports(&dir)
    };

    let response = api_over(&dir, ports).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(TaskView::try_from(response.unwrap()).unwrap().changes, None);
}

#[test]
fn it_should_show_the_pull_request_status_of_a_watched_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[Task {
            pull_request_status: Some(PullRequestStatus {
                state: PullRequestState::Open,
                review: ReviewState::ChangesRequested,
                up_to_date: false,
                checks: vec![
                    CiCheck {
                        name: "lint".to_string(),
                        result: CheckResult::Passed,
                    },
                    CiCheck {
                        name: "test".to_string(),
                        result: CheckResult::Pending,
                    },
                ],
            }),
            ..task_in(Phase::Review)
        }],
    );

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        TaskView::try_from(response.unwrap())
            .unwrap()
            .pull_request_status,
        Some(PullRequestStatusView {
            state: "open".to_string(),
            review: "changes-requested".to_string(),
            up_to_date: false,
            checks: vec![
                CiCheckView {
                    name: "lint".to_string(),
                    result: "passed".to_string()
                },
                CiCheckView {
                    name: "test".to_string(),
                    result: "pending".to_string()
                },
            ],
        })
    );
}

#[test]
fn it_should_list_the_archived_tasks_newest_first() {
    let dir = TestFactoryDir::new();
    let merged = Task {
        number: Some(TaskNumber::new(12).unwrap()),
        title: Some(TaskTitle::new("Pin todos").unwrap()),
        pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
        ..ended("pin-todos", Phase::Closed, "merged", 2)
    };
    task_repository(
        &dir,
        &[
            ended("remote-sync", Phase::Cancelled, "cancelled", 3),
            merged,
            some_task(),
            ended("today-done", Phase::Closed, "closed", 0),
        ],
    );

    let response = api(&dir).query(&here(&dir), archive(None, None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![
                ArchivedTaskView {
                    slug: "pin-todos".to_string(),
                    number: Some(12),
                    title: Some("Pin todos".to_string()),
                    description: "Add due dates".to_string(),
                    outcome: "merged".to_string(),
                    pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
                    closed_at: "2025-12-30T00:00:00+00:00".to_string(),
                    cost_usd: 0,
                    agent_seconds: 0,
                },
                ArchivedTaskView {
                    slug: "remote-sync".to_string(),
                    number: None,
                    title: None,
                    description: "Add due dates".to_string(),
                    outcome: "cancelled".to_string(),
                    pull_request_url: None,
                    closed_at: "2025-12-29T00:00:00+00:00".to_string(),
                    cost_usd: 0,
                    agent_seconds: 0,
                },
            ],
            counts: ArchiveCountsView {
                all: 2,
                merged: 1,
                closed: 0,
                cancelled: 1
            },
            more: false,
            offset: 0,
            sort: "newest".to_string(),
        }))
    );
}

#[test]
fn it_should_list_the_archived_tasks_with_their_cost_and_agent_time() {
    let dir = TestFactoryDir::new();
    let spent_in_two = Task {
        usage: Some(TaskUsage {
            planning: spent(1_200_000, 300),
            building: spent(30_000_000, 11_100),
            ..TaskUsage::default()
        }),
        ..ended("pin-todos", Phase::Closed, "merged", 2)
    };
    let unrecorded = Task {
        usage: None,
        ..ended("remote-sync", Phase::Cancelled, "cancelled", 3)
    };
    task_repository(&dir, &[spent_in_two, unrecorded]);

    let response = api(&dir).query(&here(&dir), archive(None, None, None, None));

    assert_eq!(
        archived_costs(response),
        vec![
            ("pin-todos".to_string(), 31_200_000, 11_400),
            ("remote-sync".to_string(), 0, 0),
        ]
    );
}

#[test]
fn it_should_sort_the_archive_by_cost() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            costing("cheap", 5, 0, 2),
            costing("dear", 40, 0, 3),
            costing("older-middle", 12, 0, 5),
            costing("middle", 12, 0, 4),
        ],
    );

    let response = api(&dir).query(&here(&dir), sorted_archive("cost"));

    assert_eq!(
        archived_slugs(response),
        vec!["dear", "middle", "older-middle", "cheap"]
    );
}

#[test]
fn it_should_sort_the_archive_by_agent_time() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            costing("short", 0, 600, 2),
            costing("long", 0, 11_400, 3),
            costing("middle", 0, 3_000, 4),
        ],
    );

    let response = api(&dir).query(&here(&dir), sorted_archive("longest"));

    assert_eq!(archived_slugs(response), vec!["long", "middle", "short"]);
}

#[test]
fn it_should_fail_to_list_the_archive_if_sort_is_unknown() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());

    let response = api(&dir).query(&here(&dir), sorted_archive("cheapest"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown sort 'cheapest'; expected one of: newest, cost, longest"
        ))
    );
}

#[test]
fn it_should_sum_what_the_tasks_ended_in_the_last_30_days_spent() {
    let dir = TestFactoryDir::new();
    let cancelled = Task {
        usage: Some(TaskUsage {
            planning: spent(3_000_000, 10),
            review: spent(1_000_000, 10),
            ..TaskUsage::default()
        }),
        ..ended("dropped", Phase::Cancelled, "cancelled", 3)
    };
    let in_flight = Task {
        usage: Some(TaskUsage {
            building: spent(8_000_000, 10),
            ..TaskUsage::default()
        }),
        ..named("in-flight", task_in(Phase::Building))
    };
    task_repository(
        &dir,
        &[
            costing("twenty", 20, 0, 2),
            costing("thirty", 30, 0, 20),
            cancelled,
            costing("today", 6, 0, 0),
            costing("old", 100, 0, 40),
            in_flight,
        ],
    );

    let response = api(&dir).query(&here(&dir), Query::ArchiveStats);

    assert_eq!(
        response,
        Ok(Reply::ArchiveStats(ArchiveStatsView {
            tasks_merged: 3,
            spent_usd: 60_000_000,
            median_agent_seconds: Some(0),
            median_cost_usd: Some(13_000_000),
            cost_by_phase: CostByPhaseView {
                planning: 3_000_000,
                building: 56_000_000,
                verification: 0,
                publishing: 0,
                review: 1_000_000,
            },
        }))
    );
}

#[test]
fn it_should_take_the_median_agent_time_and_cost_of_ended_tasks() {
    let medians = [
        vec![
            costing("a", 5, 600, 2),
            costing("b", 40, 9_600, 3),
            costing("c", 12, 3_000, 4),
        ],
        vec![costing("a", 5, 600, 2), costing("b", 12, 3_001, 3)],
    ]
    .map(|tasks| {
        let dir = TestFactoryDir::new();
        task_repository(&dir, &tasks);
        api(&dir).query(&here(&dir), Query::ArchiveStats)
    });

    assert_eq!(
        medians,
        [
            Ok(Reply::ArchiveStats(ArchiveStatsView {
                tasks_merged: 3,
                spent_usd: 57_000_000,
                median_agent_seconds: Some(3_000),
                median_cost_usd: Some(12_000_000),
                cost_by_phase: CostByPhaseView {
                    building: 57_000_000,
                    ..no_cost()
                },
            })),
            Ok(Reply::ArchiveStats(ArchiveStatsView {
                tasks_merged: 2,
                spent_usd: 17_000_000,
                median_agent_seconds: Some(1_800),
                median_cost_usd: Some(8_500_000),
                cost_by_phase: CostByPhaseView {
                    building: 17_000_000,
                    ..no_cost()
                },
            })),
        ]
    );
}

#[test]
fn it_should_answer_no_medians_if_no_task_ended_in_30_days() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[costing("old", 100, 60, 40)]);

    let response = api(&dir).query(&here(&dir), Query::ArchiveStats);

    assert_eq!(
        response,
        Ok(Reply::ArchiveStats(ArchiveStatsView {
            tasks_merged: 0,
            spent_usd: 0,
            median_agent_seconds: None,
            median_cost_usd: None,
            cost_by_phase: CostByPhaseView {
                planning: 0,
                building: 0,
                verification: 0,
                publishing: 0,
                review: 0,
            },
        }))
    );
}

#[test]
fn it_should_list_a_task_whose_pull_request_was_closed_as_closed() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[ended("dropped", Phase::Closed, "pull request closed", 2)],
    );

    let response = api(&dir).query(&here(&dir), archive(None, None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![archived_task("dropped", "closed", 2)],
            counts: ArchiveCountsView {
                all: 1,
                merged: 0,
                closed: 1,
                cancelled: 0
            },
            ..no_archive()
        }))
    );
}

#[test]
fn it_should_keep_an_archived_task_ended_as_it_was_if_its_route_changes() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(
        &dir,
        &[ended(SLUG, Phase::Closed, "pull request closed", 2)],
    );
    let api = api(&dir);
    api.execute(
        &here(&dir),
        Command::Route {
            task: task(),
            route: "human".to_string(),
            reason: None,
        },
    )
    .unwrap();

    let response = api.query(&here(&dir), archive(None, None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![archived_task(SLUG, "closed", 2)],
            counts: ArchiveCountsView {
                all: 1,
                merged: 0,
                closed: 1,
                cancelled: 0
            },
            ..no_archive()
        }))
    );
}

#[test]
fn it_should_list_only_the_archived_tasks_that_match_the_search() {
    let dir = TestFactoryDir::new();
    let titled_due = Task {
        title: Some(TaskTitle::new("Due dates").unwrap()),
        description: TaskDescription::new("Something else").unwrap(),
        ..ended("by-title", Phase::Closed, "closed", 3)
    };
    let unrelated = Task {
        description: TaskDescription::new("Remote sync").unwrap(),
        ..ended("unrelated", Phase::Cancelled, "cancelled", 3)
    };
    task_repository(
        &dir,
        &[
            ended("by-description", Phase::Cancelled, "cancelled", 2),
            titled_due,
            unrelated,
        ],
    );

    let response = api(&dir).query(&here(&dir), archive(Some(" DUE "), None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![
                archived_task("by-description", "cancelled", 2),
                ArchivedTaskView {
                    title: Some("Due dates".to_string()),
                    description: "Something else".to_string(),
                    ..archived_task("by-title", "merged", 3)
                },
            ],
            counts: ArchiveCountsView {
                all: 2,
                merged: 1,
                closed: 0,
                cancelled: 1
            },
            ..no_archive()
        }))
    );
}

#[test]
fn it_should_list_only_the_archived_tasks_of_an_outcome() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            ended("one", Phase::Cancelled, "cancelled", 2),
            ended("two", Phase::Closed, "closed", 2),
            ended("three", Phase::Closed, "closed", 3),
        ],
    );

    let response = api(&dir).query(&here(&dir), archive(None, Some("cancelled"), None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![archived_task("one", "cancelled", 2)],
            counts: ArchiveCountsView {
                all: 3,
                merged: 2,
                closed: 0,
                cancelled: 1
            },
            ..no_archive()
        }))
    );
}

#[test]
fn it_should_page_the_archived_tasks() {
    let dir = TestFactoryDir::new();
    task_repository(
        &dir,
        &[
            ended("newest", Phase::Closed, "closed", 1),
            ended("middle", Phase::Closed, "closed", 2),
            ended("oldest", Phase::Closed, "closed", 3),
        ],
    );
    let page = |offset| api(&dir).query(&here(&dir), archive(None, None, Some(offset), Some(1)));
    let counts = ArchiveCountsView {
        all: 3,
        merged: 3,
        closed: 0,
        cancelled: 0,
    };

    assert_eq!(
        [page(1), page(2)],
        [
            Ok(Reply::Archive(ArchiveView {
                tasks: vec![archived_task("middle", "merged", 2)],
                counts,
                more: true,
                offset: 1,
                ..no_archive()
            })),
            Ok(Reply::Archive(ArchiveView {
                tasks: vec![archived_task("oldest", "merged", 3)],
                counts,
                more: false,
                offset: 2,
                ..no_archive()
            })),
        ]
    );
}

#[test]
fn it_should_fail_to_list_the_archive_if_limit_is_out_of_range() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[]);

    let response = api(&dir).query(&here(&dir), archive(None, None, None, Some(0)));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "limit must be between 1 and 200, not 0"
        ))
    );
}

#[test]
fn it_should_fail_to_list_the_archive_if_outcome_is_unknown() {
    let dir = TestFactoryDir::new();
    task_repository(&dir, &[]);

    let response = api(&dir).query(&here(&dir), archive(None, Some("lost"), None, None));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "unknown outcome 'lost'; expected one of: merged, closed, cancelled"
        ))
    );
}

#[test]
fn it_should_leave_archived_tasks_out_of_the_list() {
    let dir = TestFactoryDir::new();
    let today = ended("today-done", Phase::Closed, "closed", 0);
    task_repository(
        &dir,
        &[
            ended("yesterday-cancel", Phase::Cancelled, "cancelled", 1),
            today.clone(),
        ],
    );

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![idle(today)])))
    );
}

#[test]
fn it_should_show_an_archived_task_with_its_status() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[ended(SLUG, Phase::Cancelled, "cancelled", 7)]);

    let response = api(&dir).query(&here(&dir), Query::Status { task: task() });

    assert_eq!(
        response,
        Ok(Reply::Task(TaskView {
            task_dir: Some(dir.paths().task_dir(&slug()).display().to_string()),
            attachments: Some(vec![]),
            archived: true,
            ..TaskView::from(ended(SLUG, Phase::Cancelled, "cancelled", 7))
        }))
    );
}

/// The archived task `slug` ended with `outcome` `days` days before
/// `now()`, with nothing spent.
fn archived_task(slug: &str, outcome: &str, days: i64) -> ArchivedTaskView {
    ArchivedTaskView {
        slug: slug.to_string(),
        number: None,
        title: None,
        description: "Add due dates".to_string(),
        outcome: outcome.to_string(),
        pull_request_url: None,
        closed_at: (now() - chrono::Duration::days(days)).to_rfc3339(),
        cost_usd: 0,
        agent_seconds: 0,
    }
}

/// An empty first page of the archive, newest first.
fn no_archive() -> ArchiveView {
    ArchiveView {
        tasks: vec![],
        counts: ArchiveCountsView {
            all: 0,
            merged: 0,
            closed: 0,
            cancelled: 0,
        },
        more: false,
        offset: 0,
        sort: "newest".to_string(),
    }
}

fn no_cost() -> CostByPhaseView {
    CostByPhaseView {
        planning: 0,
        building: 0,
        verification: 0,
        publishing: 0,
        review: 0,
    }
}

fn archive(
    search: Option<&str>,
    outcome: Option<&str>,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Query {
    Query::Archive {
        search: search.map(String::from),
        outcome: outcome.map(String::from),
        sort: None,
        offset,
        limit,
    }
}

/// A task merged `days` ago whose agents cost `dollars` over `seconds`.
fn costing(slug: &str, dollars: u64, seconds: u64, days: i64) -> Task {
    Task {
        usage: Some(TaskUsage {
            building: spent(dollars * 1_000_000, seconds),
            ..TaskUsage::default()
        }),
        ..ended(slug, Phase::Closed, "merged", days)
    }
}

fn sorted_archive(sort: &str) -> Query {
    Query::Archive {
        search: None,
        outcome: None,
        sort: Some(sort.to_string()),
        offset: None,
        limit: None,
    }
}

fn archived_slugs(reply: Result<Reply, ApiError>) -> Vec<String> {
    archived_costs(reply)
        .into_iter()
        .map(|(slug, _, _)| slug)
        .collect()
}

/// Each archived task listed, with its cost and agent seconds.
fn archived_costs(reply: Result<Reply, ApiError>) -> Vec<(String, u64, u64)> {
    ArchiveView::try_from(reply.unwrap())
        .unwrap()
        .tasks
        .into_iter()
        .map(|task| (task.slug, task.cost_usd, task.agent_seconds))
        .collect()
}

fn named(slug: &str, task: Task) -> Task {
    Task {
        slug: TaskSlug::new(slug).unwrap(),
        ..task
    }
}

fn activity(before: Option<&str>, limit: Option<u32>) -> Query {
    Query::Activity {
        before: before.map(String::from),
        limit,
    }
}

/// A task created at `hour` o'clock on the day every test starts.
fn created_at(slug: &str, hour: u32) -> Task {
    let at = now() + chrono::Duration::hours(hour as i64);
    Task::create(
        TaskSlug::new(slug).unwrap(),
        TaskDescription::new("A task").unwrap(),
        at,
    )
}

fn titled(task: Task, title: &str) -> Task {
    Task {
        title: Some(TaskTitle::new(title).unwrap()),
        ..task
    }
}

/// The task, title and time of each entry of an activity.
fn activity_of(reply: Result<Reply, ApiError>) -> Vec<(String, Option<String>, String)> {
    ActivityView::try_from(reply.unwrap())
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| {
            let at = match entry.entry {
                TimelineEntryView::History { at, .. } => at,
                other => panic!("unexpected entry {other:?}"),
            };
            (entry.task, entry.title, at)
        })
        .collect()
}

/// The name of the project of the repository in a test's directory.
const PROJECT: &str = "repository";

/// When every test's clock says it is.
const AT: &str = "2026-01-01T00:00:00+00:00";

/// When a clock an hour ahead of the tasks' says it is.
const LATER: &str = "2026-01-01T01:00:00+00:00";

/// Why a task in planning has no playbook in a project with none.
const NO_PLANNING_PLAYBOOK: &str =
    "no playbook declared for planning; set `playbook` under [planning] in the config";

/// Why an agent sent a task back to planning.
const GAP: &str = "the plan never says how dates are stored";
/// Why a task in planning cannot run in a project with no playbooks.
const NOT_READY: &str = "project 'repository' is not ready: no playbook declared for planning; set \
                         `playbook` under [planning] in the config; no playbook declared for \
                         building; set `playbook` under [building] in the config; no playbook \
                         declared for verification; set `playbook` under [verification] in the \
                         config; no playbook declared for publishing; set `playbook` under \
                         [publishing] in the config; no playbook declared for revise; set \
                         `playbook` under [revise] in the config";

/// A line of a session log where the agent spoke.
const ASSISTANT_LINE: &str = r#"{"type":"assistant","message":{"content":[]}}"#;

/// The line a session log ends with when its agent finished.
const RESULT_LINE: &str = r#"{"type":"result","total_cost_usd":1.04,"usage":{"output_tokens":9982,"cache_creation_input_tokens":59690}}"#;

/// A task list of 5 tasks, 2 of them done.
const TASK_LIST_2_OF_5: &str = "## Walking skeleton\n\n\
                                - [x] Create the types\n\n\
                                ## Behaviour\n\n\
                                - [x] Add a due date\n\
                                - [ ] Show the due date\n\
                                - [ ] Sort by due date\n\
                                - [ ] Fail on a bad date\n";

#[test]
fn it_should_attach_an_image_to_a_task_in_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);

    let response = api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "01-screenshot.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "01-screenshot.png"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "screenshot.png", MediaType::Png)]
    );
    assert_eq!(
        attachments
            .content(
                &slug(),
                &attachment(1, "screenshot.png", MediaType::Png).name
            )
            .unwrap(),
        image()
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_number_attachments_in_the_order_attached() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "screenshot.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), attach("My Mockup (v2).JPEG", "image/jpeg"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "02-my-mockup-v2.jpg".to_string(),
            media_type: "image/jpeg".to_string(),
            bytes: 4,
            path: attached_at(&dir, "02-my-mockup-v2.jpg"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![
            attachment(1, "screenshot.png", MediaType::Png),
            attachment(2, "my-mockup-v2", MediaType::Jpeg)
        ]
    );
}

#[test]
fn it_should_attach_to_a_blocked_task_and_to_a_plan_waiting_for_review() {
    let blocked = Task {
        blocked: Some("which format?".to_string()),
        ..task_in(Phase::Building)
    };
    let names: Vec<Result<Reply, ApiError>> = [blocked, task_in(Phase::ReadyToBuild)]
        .into_iter()
        .map(|task| {
            let dir = TestFactoryDir::new();
            config_repository(&dir, &some_config());
            task_repository(&dir, &[task]);
            api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"))
        })
        .map(|reply| {
            reply.map(|reply| match reply {
                Reply::Attachment(view) => Reply::Attachment(AttachmentView {
                    path: String::new(),
                    ..view
                }),
                other => other,
            })
        })
        .collect();

    let attached = Ok(Reply::Attachment(AttachmentView {
        name: "01-screenshot.png".to_string(),
        media_type: "image/png".to_string(),
        bytes: 4,
        path: String::new(),
    }));
    assert_eq!(names, vec![attached.clone(), attached]);
}

#[test]
fn it_should_fail_to_attach_if_the_task_does_not_wait_on_a_human() {
    let refusals: Vec<(Result<Reply, ApiError>, Vec<Attachment>)> =
        [Phase::Planning, Phase::Closed]
            .into_iter()
            .map(|phase| {
                let dir = TestFactoryDir::new();
                config_repository(&dir, &some_config());
                task_repository(&dir, &[task_in(phase)]);
                let response =
                    api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));
                (response, attachment_repository(&dir).list(&slug()).unwrap())
            })
            .collect();

    assert_eq!(
        refusals,
        vec![
            (
                Err(ApiError::new(
                    ErrorCode::IllegalMove,
                    "cannot attach images to a task in planning"
                )),
                vec![]
            ),
            (
                Err(ApiError::new(
                    ErrorCode::IllegalMove,
                    "cannot attach images to a task in closed"
                )),
                vec![]
            ),
        ]
    );
}

#[test]
fn it_should_fail_to_attach_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), attach("screenshot.png", "image/png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_detach_an_image_of_a_backlog_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);
    attached(&attachments, "b.jpg", MediaType::Jpeg);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "01-a.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "01-a.png"),
        }))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(2, "b", MediaType::Jpeg)]
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_number_the_next_image_after_a_detach() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);
    attached(&attachments, "b.jpg", MediaType::Jpeg);
    api(&dir).execute(&here(&dir), detach("01-a.png")).unwrap();

    let response = api(&dir).execute(&here(&dir), attach("c.png", "image/png"));

    assert_eq!(
        response,
        Ok(Reply::Attachment(AttachmentView {
            name: "03-c.png".to_string(),
            media_type: "image/png".to_string(),
            bytes: 4,
            path: attached_at(&dir, "03-c.png"),
        }))
    );
}

#[test]
fn it_should_fail_to_detach_if_the_task_is_past_the_backlog() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[task_in(Phase::Planning)]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::IllegalMove,
            "cannot remove images from a task in planning"
        ))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "a", MediaType::Png)]
    );
}

#[test]
fn it_should_fail_to_detach_an_image_the_task_does_not_list() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    let tasks = task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "a.png", MediaType::Png);

    let response = api(&dir).execute(&here(&dir), detach("../task.json"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::AttachmentNotFound,
            "attachment '../task.json' not found for task 'add-due-dates'"
        ))
    );
    assert_eq!(
        attachments.list(&slug()).unwrap(),
        vec![attachment(1, "a.png", MediaType::Png)]
    );
    assert_eq!(tasks.list().unwrap(), vec![some_task()]);
}

#[test]
fn it_should_fail_to_detach_if_the_task_is_missing() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[]);

    let response = api(&dir).execute(&here(&dir), detach("01-a.png"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::NotFound,
            "task 'add-due-dates' not found"
        ))
    );
}

#[test]
fn it_should_fail_to_attach_if_it_is_not_an_image() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);

    let response = api(&dir).execute(&here(&dir), attach("notes.pdf", "application/pdf"));

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::InvalidInput,
            "an image must be PNG, JPEG, GIF or WebP, not 'application/pdf'"
        ))
    );
    assert_eq!(attachment_repository(&dir).list(&slug()).unwrap(), vec![]);
}

#[test]
fn it_should_list_the_attachments_in_the_task_status() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    let attachments = attachment_repository(&dir);
    attached(&attachments, "screenshot.png", MediaType::Png);
    attached(&attachments, "mockup.jpg", MediaType::Jpeg);
    let empty = TestFactoryDir::new();
    config_repository(&empty, &some_config());
    task_repository(&empty, &[some_task()]);

    let status = api(&dir).query(&here(&dir), Query::Status { task: task() });
    let without_folder = api(&empty).query(&here(&empty), Query::Status { task: task() });
    let list = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        attachments_of(status),
        vec![Some(vec![
            AttachmentView {
                name: "01-screenshot.png".to_string(),
                media_type: "image/png".to_string(),
                bytes: 4,
                path: attached_at(&dir, "01-screenshot.png"),
            },
            AttachmentView {
                name: "02-mockup.jpg".to_string(),
                media_type: "image/jpeg".to_string(),
                bytes: 4,
                path: attached_at(&dir, "02-mockup.jpg"),
            },
        ])]
    );
    assert_eq!(attachments_of(without_folder), vec![Some(vec![])]);
    assert_eq!(attachments_of(list), vec![None]);
}

#[test]
fn it_should_read_an_attachment_by_its_name() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    attached(
        &attachment_repository(&dir),
        "screenshot.png",
        MediaType::Png,
    );

    let response = api(&dir).query(
        &here(&dir),
        Query::Attachment {
            task: task(),
            name: "01-screenshot.png".to_string(),
        },
    );

    assert_eq!(
        response,
        Ok(Reply::AttachmentContent(AttachmentContentView {
            name: "01-screenshot.png".to_string(),
            media_type: "image/png".to_string(),
            content: image(),
        }))
    );
}

#[test]
fn it_should_fail_to_read_an_attachment_the_task_does_not_list() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());
    task_repository(&dir, &[some_task()]);
    attached(
        &attachment_repository(&dir),
        "screenshot.png",
        MediaType::Png,
    );

    let refusals: Vec<Result<Reply, ApiError>> = ["../task.json", "09-nothing.png"]
        .into_iter()
        .map(|name| {
            api(&dir).query(
                &here(&dir),
                Query::Attachment {
                    task: task(),
                    name: name.to_string(),
                },
            )
        })
        .collect();

    assert_eq!(
        refusals,
        vec![
            Err(ApiError::new(
                ErrorCode::AttachmentNotFound,
                "attachment '../task.json' not found for task 'add-due-dates'"
            )),
            Err(ApiError::new(
                ErrorCode::AttachmentNotFound,
                "attachment '09-nothing.png' not found for task 'add-due-dates'"
            )),
        ]
    );
}

#[test]
fn it_should_record_the_pull_request_status_a_watch_reads() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        waiting_for: Some(ReviewWait::Checks),
        pull_request_status: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            decisions: vec![approval("alice", false, REVIEW_HEAD)],
            check_runs: vec![
                ci_check("lint", CheckResult::Passed),
                ci_check("test", CheckResult::Pending),
            ],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        pull_request_status: Some(PullRequestStatus {
            state: PullRequestState::Open,
            review: ReviewState::Approved,
            up_to_date: true,
            checks: vec![
                ci_check("lint", CheckResult::Passed),
                ci_check("test", CheckResult::Pending),
            ],
        }),
        ..waiting
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_changes_requested_if_a_reviewer_s_latest_decision_requests_them() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        waiting_for: Some(ReviewWait::Approval),
        pull_request_status: None,
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&waiting));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            decisions: vec![
                decision("alice", false, ReviewDecisionKind::Approved, REVIEW_HEAD, 1),
                decision(
                    "bob",
                    false,
                    ReviewDecisionKind::ChangesRequested,
                    REVIEW_HEAD,
                    2,
                ),
            ],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        pull_request_status: Some(PullRequestStatus {
            review: ReviewState::ChangesRequested,
            ..open_status()
        }),
        ..waiting
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_the_pull_request_status_of_a_watch_that_changes_nothing_else() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let pending = Task {
        waiting_for: Some(ReviewWait::Approval),
        pull_request_status: Some(PullRequestStatus {
            checks: vec![ci_check("test", CheckResult::Pending)],
            ..open_status()
        }),
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&pending));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            check_runs: vec![ci_check("test", CheckResult::Passed)],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        pull_request_status: Some(PullRequestStatus {
            checks: vec![ci_check("test", CheckResult::Passed)],
            ..open_status()
        }),
        ..pending
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_leave_a_task_unchanged_while_ci_runs() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        ..reviewing()
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_a_comment_waiting_for_an_outcome() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![observed("r12", "alice").handed_to(1)])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_changes_requested() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let summary = ReviewComment {
        body: "split this up".to_string(),
        ..observed("v31", "alice")
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![summary.clone()],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![summary.handed_to(1)])
    );
}

#[test]
fn it_should_send_a_task_to_revise_for_conflicts() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            mergeability: Mergeability::Conflicting,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "rebase", vec![ReviseReason::Rebase]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_a_task_to_revise_for_red_ci() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Failed(vec!["test".to_string()]),
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "ci", vec![ReviseReason::Ci]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_send_a_task_to_revise_once_for_several_reasons() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            mergeability: Mergeability::Conflicting,
            checks: ChecksState::Failed(vec!["lint".to_string()]),
            comments: vec![observed("r12", "alice"), observed("c7", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(
        reviewing(),
        "rebase, ci, comments",
        vec![
            ReviseReason::Rebase,
            ReviseReason::Ci,
            ReviseReason::Comments,
        ],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (
            vec![expected],
            vec![
                observed("r12", "alice").handed_to(1),
                observed("c7", "bob").handed_to(1)
            ]
        )
    );
}

#[test]
fn it_should_rebase_and_push_a_task_that_is_only_behind() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = after(
        read_as(reviewing(), behind_pr()),
        "rebased",
        Phase::Review,
        Phase::Review,
        Some("onto main"),
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            worktrees.rebased(),
            worktrees.pushed()
        ),
        (vec![expected], vec![slug()], vec![slug()])
    );
}

#[test]
fn it_should_send_a_task_to_revise_if_its_rebase_stops() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        behind_pr().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
            .failing_rebase("CONFLICT (content): src/todo.rs"),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = revised(
        read_as(reviewing(), behind_pr()),
        "rebase",
        vec![ReviseReason::Rebase],
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.pushed()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_fail_the_watch_if_the_base_of_a_behind_task_cannot_be_fetched() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        behind_pr().into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: Arc::new(
                InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                    .failing_fetch("`git fetch origin main` failed: Could not resolve host"),
            ),
            pull_requests,
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Internal,
            "`git fetch origin main` failed: Could not resolve host"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![reviewing()]);
}

#[test]
fn it_should_not_wait_on_a_comment_with_an_outcome_or_a_factory_reply() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let comments = FileCommentRepository::new(dir.paths());
    let reply = ReviewComment {
        from_factory: true,
        ..observed("r14", "sergi")
    };
    comments.insert(&slug(), &answered("r12")).unwrap();
    comments.insert(&slug(), &reply).unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice"), observed("r14", "sergi")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![answered("r12"), reply])
    );
}

#[test]
fn it_should_wait_on_a_new_comment_in_an_answered_thread() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("r12"))
        .unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice"), observed("r13", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (
            vec![expected],
            vec![answered("r12"), observed("r13", "alice").handed_to(1)]
        )
    );
}

#[test]
fn it_should_decide_the_route_when_it_first_sees_the_task() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let review: PullRequestReview = ReviewPr {
        checks: ChecksState::Pending,
        labels: vec![],
        ..auto_review()
    }
    .into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(decided_auto()),
        ..after(
            unrouted,
            "route auto",
            Phase::Review,
            Phase::Review,
            Some(""),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (vec![expected], vec![(review.pull_request, RouteKind::Auto)])
    );
}

#[test]
fn it_should_decide_human_for_touched_human_paths_and_failing_human_checks() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let review: PullRequestReview = ReviewPr {
        checks: ChecksState::Pending,
        files: vec!["migrations/0003_due.sql".to_string()],
        ..auto_review()
    }
    .into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        review.clone(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests.clone())
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![
                RouteReason::HumanPath {
                    file: "migrations/0003_due.sql".to_string(),
                    glob: "migrations/**".to_string(),
                },
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
            ],
            set_by_person: false,
            basis: basis(),
        }),
        ..after(
            unrouted,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("touches migrations/0003_due.sql (migrations/**); human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.labels()),
        (
            vec![expected],
            vec![(review.pull_request, RouteKind::Human)]
        )
    );
}

#[test]
fn it_should_decide_human_for_a_task_stored_as_published_without_complexity() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let legacy = Task {
        route: None,
        reported_risks: vec![],
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&legacy));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::NoComplexity],
            set_by_person: false,
            basis: RouteBasis {
                reports: 0,
                ..basis()
            },
        }),
        ..after(
            legacy,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("no complexity reported"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_merge_a_ready_task_on_an_auto_route() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestReview = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        review.clone(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            pull_requests.merges(),
            worktrees.branches()
        ),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Squash)],
            vec![]
        )
    );
}

#[test]
fn it_should_merge_with_the_repository_s_method_if_none_is_set() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            merging: MergingConfig { method: None },
            ..solo()
        },
    );
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestReview = auto_review().into();
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_review(&slug(), review.clone())
            .allowing(MergeMethod::Merge),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = merged(reviewing(), "route auto", "merge");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Merge)]
        )
    );
}

#[test]
fn it_should_wait_for_approval_on_a_human_route() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        human_review().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..human_reviewing()
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            expected.waits_on(),
            pull_requests.merges()
        ),
        (vec![expected.clone()], WaitingFor::Human, vec![])
    );
}

#[test]
fn it_should_merge_a_human_route_approved_on_github_after_the_last_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        approved_pr().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        read_as(human_reviewing(), approved_pr()),
        "route human, approved by alice",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_merge_a_human_route_approved_with_an_approve_comment() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let approve = ReviewComment {
        body: "/approve\nlooks good".to_string(),
        created_at: now() + chrono::Duration::minutes(5),
        ..observed("c40", "sergi")
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![approve],
            ..human_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        human_reviewing(),
        "route human, approved by sergi",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ignore_an_approval_before_the_last_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let outdated = ReviewPr {
        decisions: vec![approval("alice", false, "a1b2c3")],
        ..human_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        outdated.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..read_as(human_reviewing(), outdated)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_ignore_an_approval_from_a_bot() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let by_a_bot = ReviewPr {
        decisions: vec![approval("ci-bot[bot]", true, REVIEW_HEAD)],
        ..human_review()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        by_a_bot.clone().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..read_as(human_reviewing(), by_a_bot)
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_block_a_task_in_review_if_the_merge_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let review: PullRequestReview = auto_review().into();
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_review(&slug(), review.clone())
            .failing_merge("Head branch was modified"),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        blocked: Some("merge failed: Head branch was modified".to_string()),
        phase: Phase::Review,
        ..after(
            ready(reviewing(), "route auto"),
            "merge failed",
            Phase::Merging,
            Phase::Review,
            Some("Head branch was modified"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Squash)]
        )
    );
}

#[test]
fn it_should_postpone_the_merge_if_the_task_is_not_ready_any_more() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let merging = ready(reviewing(), "route auto");
    let tasks = task_repository(&dir, std::slice::from_ref(&merging));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        phase: Phase::Review,
        ..after(
            merging,
            "merge postponed",
            Phase::Merging,
            Phase::Review,
            Some("comments"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_close_a_task_merged_outside_the_factory() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        phase: Phase::Closed,
        worktree_path: None,
        ..after(
            read_as(reviewing(), merged_pr()),
            "merged outside",
            Phase::Review,
            Phase::Closed,
            None,
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_close_a_task_whose_pull_request_was_closed_even_if_blocked() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let blocked = Task {
        blocked: Some("round cap reached in review".to_string()),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&blocked));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            state: PullRequestState::Closed,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        phase: Phase::Closed,
        blocked: None,
        worktree_path: None,
        ..after(
            read_as(
                blocked,
                ReviewPr {
                    state: PullRequestState::Closed,
                    ..auto_review()
                },
            ),
            "pull request closed",
            Phase::Review,
            Phase::Closed,
            None,
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_block_a_merged_task_whose_worktree_has_uncommitted_files() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        auto_review().into(),
    ));
    let worktrees = Arc::new(InMemoryWorktreeRepository::with(
        Worktree::for_task(&slug(), "main"),
        1,
        1,
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's worktree has 1 uncommitted file(s) that would be lost; commit or \
             delete them, then close again"
                .to_string(),
        ),
        ..ready(reviewing(), "route auto")
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_block_a_task_in_review_at_the_round_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let thrice = Task {
        revise_rounds: 3,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&thrice));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..after(
            thrice,
            "round cap reached",
            Phase::Review,
            Phase::Review,
            Some("comments"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            stored_comments(&dir),
            expected.waits_on()
        ),
        (
            vec![expected.clone()],
            vec![observed("c9", "bob")],
            WaitingFor::Human
        )
    );
}

#[test]
fn it_should_start_a_round_again_once_a_capped_task_is_answered() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let capped = Task {
        revise_rounds: 3,
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..reviewing()
    };
    let answered = capped.answer(None, None, now()).unwrap();
    let tasks = task_repository(&dir, std::slice::from_ref(&answered));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(answered, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), expected.revise_rounds),
        (vec![expected.clone()], 1)
    );
}

#[test]
fn it_should_stamp_comments_with_a_round_number_an_answer_does_not_reset() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let capped = Task {
        revise_rounds: 3,
        revise_round: 3,
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..reviewing()
    };
    let answered_cap = capped.answer(None, None, now()).unwrap();
    let tasks = task_repository(&dir, std::slice::from_ref(&answered_cap));
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered("r12"))
        .unwrap();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice"), observed("c20", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(answered_cap, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            (expected.revise_rounds, expected.revise_round),
            stored_comments(&dir)
        ),
        (
            vec![expected.clone()],
            (1, 4),
            vec![answered("r12"), observed("c20", "bob").handed_to(4)]
        )
    );
}

#[test]
fn it_should_decide_the_route_again_after_a_finding_outcome_without_a_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered_with_finding("r15", "F4"))
        .unwrap();
    finding_repository(
        &dir,
        &[Finding {
            severity: Severity::Medium,
            ..finding("F4", FindingStatus::Left)
        }],
    );
    let review: PullRequestReview = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::RevisedFinding {
                finding: FindingId::new("F4").unwrap(),
                severity: Severity::Medium,
            }],
            set_by_person: false,
            basis: RouteBasis {
                revised_findings: vec![(FindingId::new("F4").unwrap(), Severity::Medium)],
                ..basis()
            },
        }),
        ..after(
            reviewing(),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("revise finding F4 is medium"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            pull_requests.merges(),
            pull_requests.labels()
        ),
        (
            vec![expected],
            vec![],
            vec![(review.pull_request, RouteKind::Human)]
        )
    );
}

#[test]
fn it_should_merge_an_auto_route_whose_revise_finding_is_low() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    FileCommentRepository::new(dir.paths())
        .insert(&slug(), &answered_with_finding("r15", "F4"))
        .unwrap();
    finding_repository(
        &dir,
        &[Finding {
            severity: Severity::Low,
            ..finding("F4", FindingStatus::Left)
        }],
    );
    let review: PullRequestReview = auto_review().into();
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        review.clone(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = merged(reviewing(), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (
            vec![expected],
            vec![(review.pull_request, MergeMethod::Squash)]
        )
    );
}

#[test]
fn it_should_decide_the_route_again_after_a_needs_decision_finding_without_a_push() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    finding_repository(
        &dir,
        &[Finding {
            asked_human: true,
            ..finding("F5", FindingStatus::Fixed)
        }],
    );
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        auto_review().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::FindingDecided {
                finding: FindingId::new("F5").unwrap(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                decided_findings: vec![FindingId::new("F5").unwrap()],
                ..basis()
            },
        }),
        ..after(
            reviewing(),
            "route human",
            Phase::Review,
            Phase::Review,
            Some("finding F5 needed a decision"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_not_run_human_checks_again_if_the_basis_is_unchanged() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            ..auto_review()
        }
        .into(),
    ));
    let checks = Arc::new(FakeCheckRunner::passing());
    let api = api_over(
        &dir,
        Ports {
            checks: checks.clone(),
            ..watching(&dir, pull_requests)
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(decided_auto()),
        ..after(
            unrouted,
            "route auto",
            Phase::Review,
            Phase::Review,
            Some(""),
        )
    };

    let watches: Vec<_> = (0..2)
        .map(|_| api.execute(&here(&dir), Command::Watch { task: task() }))
        .collect();

    assert_eq!(
        watches,
        vec![replied(expected.clone()), replied(expected.clone())]
    );
    assert_eq!((tasks.list().unwrap(), checks.runs()), (vec![expected], 1));
}

#[test]
fn it_should_decide_the_route_again_before_merging_a_new_head() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_paths: vec![HumanPath::new("migrations/**").unwrap()],
                ..solo().review
            },
            ..solo()
        },
    );
    let merging = ready(reviewing(), "route auto");
    let tasks = task_repository(&dir, std::slice::from_ref(&merging));
    let first: PullRequestReview = auto_review().into();
    let pushed = PullRequestReview {
        pull_request: PullRequest {
            head: "b4d5e6f".to_string(),
            ..first.pull_request.clone()
        },
        files: vec!["migrations/0003_due.sql".to_string()],
        ..first.clone()
    };
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_review(&slug(), first)
            .changing_after_the_first_read(&slug(), pushed),
    );
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));
    let rerouted = Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanPath {
                file: "migrations/0003_due.sql".to_string(),
                glob: "migrations/**".to_string(),
            }],
            set_by_person: false,
            basis: RouteBasis {
                head: "b4d5e6f".to_string(),
                ..basis()
            },
        }),
        ..after(
            merging,
            "route human",
            Phase::Merging,
            Phase::Merging,
            Some("touches migrations/0003_due.sql (migrations/**)"),
        )
    };
    let expected = Task {
        phase: Phase::Review,
        ..after(
            rerouted,
            "merge postponed",
            Phase::Merging,
            Phase::Review,
            Some("waiting for approval"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_wait_for_approval_while_a_change_request_on_the_head_stands() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[human_reviewing()]);
    let requested = ReviewPr {
        decisions: vec![
            decision("alice", false, ReviewDecisionKind::Approved, REVIEW_HEAD, 1),
            decision(
                "alice",
                false,
                ReviewDecisionKind::ChangesRequested,
                REVIEW_HEAD,
                2,
            ),
        ],
        ..human_review()
    };
    let expected = Task {
        waiting_for: Some(ReviewWait::Approval),
        pull_request_status: Some(PullRequestStatus {
            review: ReviewState::ChangesRequested,
            ..open_status()
        }),
        ..human_reviewing()
    };
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        requested.into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests.clone()));

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), pull_requests.merges()),
        (vec![expected], vec![])
    );
}

#[test]
fn it_should_fail_a_watch_if_gh_fails() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[reviewing()]);
    let pull_requests = Arc::new(
        FakePullRequestRepository::with_review(&slug(), auto_review().into())
            .failing_lookup("gh pr view add-due-dates: HTTP 502: Bad Gateway"),
    );
    let api = api_over(&dir, watching(&dir, pull_requests));

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(
        response,
        Err(ApiError::new(
            ErrorCode::Internal,
            "gh pr view add-due-dates: HTTP 502: Bad Gateway"
        ))
    );
    assert_eq!(tasks.list().unwrap(), vec![reviewing()]);
}

#[test]
fn it_should_decide_human_only_for_the_human_checks_that_fail() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_checks: [
                    ("coverage".to_string(), "cargo llvm-cov".to_string()),
                    (
                        "migrations".to_string(),
                        "scripts/migrations-safe".to_string(),
                    ),
                ]
                .into_iter()
                .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let unrouted = Task {
        route: None,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&unrouted));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests)
        },
    );
    let expected = Task {
        waiting_for: Some(ReviewWait::Checks),
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::HumanCheckFailed {
                check: "coverage".to_string(),
            }],
            set_by_person: false,
            basis: basis(),
        }),
        ..after(
            unrouted,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_record_a_human_route_whose_reasons_changed() {
    let dir = TestFactoryDir::new();
    config_repository(
        &dir,
        &FactoryConfig {
            review: ReviewConfig {
                human_checks: [("coverage".to_string(), "cargo llvm-cov".to_string())]
                    .into_iter()
                    .collect(),
                ..solo().review
            },
            ..solo()
        },
    );
    let forced = Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::ForcedByPerson { reason: None }],
        set_by_person: true,
        basis: RouteBasis {
            head: "an-older-head".to_string(),
            reports: 1,
            ..RouteBasis::default()
        },
    };
    let human = Task {
        route: Some(forced.clone()),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&human));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            labels: vec!["route:human".to_string()],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(
        &dir,
        Ports {
            checks: Arc::new(FakeCheckRunner::failing(&["coverage"])),
            ..watching(&dir, pull_requests)
        },
    );
    let expected = Task {
        route: Some(Route {
            reasons: vec![
                RouteReason::ForcedByPerson { reason: None },
                RouteReason::HumanCheckFailed {
                    check: "coverage".to_string(),
                },
            ],
            basis: basis(),
            ..forced
        }),
        waiting_for: Some(ReviewWait::Checks),
        ..after(
            human,
            "route human",
            Phase::Review,
            Phase::Review,
            Some("forced by a person; human check 'coverage' failed"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_keep_a_human_route_human_without_history_when_a_rule_stops_applying() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let checked = Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::HumanCheckFailed {
            check: "coverage".to_string(),
        }],
        set_by_person: false,
        basis: RouteBasis {
            head: "an-older-head".to_string(),
            reports: 1,
            ..RouteBasis::default()
        },
    };
    let human = Task {
        route: Some(checked.clone()),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&human));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            checks: ChecksState::Pending,
            labels: vec!["route:human".to_string()],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        route: Some(Route {
            basis: basis(),
            ..checked
        }),
        waiting_for: Some(ReviewWait::Checks),
        ..human
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_hand_waiting_comments_to_the_task_s_next_round() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let once = Task {
        revise_rounds: 1,
        revise_round: 1,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&once));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(once, "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), stored_comments(&dir)),
        (vec![expected], vec![observed("r12", "alice").handed_to(2)])
    );
}

#[test]
fn it_should_stop_waiting_for_checks_once_a_task_goes_to_revise() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        waiting_for: Some(ReviewWait::Checks),
        ..reviewing()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("r12", "alice")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = revised(reviewing(), "comments", vec![ReviseReason::Comments]);

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_waiting_for_checks_once_a_task_is_blocked_at_the_round_cap() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let thrice = Task {
        revise_rounds: 3,
        ..reviewing()
    };
    let waiting = Task {
        waiting_for: Some(ReviewWait::Checks),
        ..thrice.clone()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        ReviewPr {
            comments: vec![observed("c9", "bob")],
            ..auto_review()
        }
        .into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = Task {
        blocked: Some("round cap reached in review: 3 revise round(s); comments".to_string()),
        ..after(
            thrice,
            "round cap reached",
            Phase::Review,
            Phase::Review,
            Some("comments"),
        )
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_stop_waiting_for_approval_once_a_human_route_is_approved() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let waiting = Task {
        waiting_for: Some(ReviewWait::Approval),
        ..human_reviewing()
    };
    let tasks = task_repository(&dir, &[waiting]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        approved_pr().into(),
    ));
    let api = api_over(&dir, watching(&dir, pull_requests));
    let expected = merged(
        read_as(human_reviewing(), approved_pr()),
        "route human, approved by alice",
        "squash",
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(tasks.list().unwrap(), vec![expected]);
}

#[test]
fn it_should_close_a_task_in_merging_as_merged_if_its_pull_request_was_merged_meanwhile() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let tasks = task_repository(&dir, &[ready(reviewing(), "route auto")]);
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests: pull_requests.clone(),
            ..ports(&dir)
        },
    );
    let expected = merged(read_as(reviewing(), merged_pr()), "route auto", "squash");

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (
            tasks.list().unwrap(),
            pull_requests.merges(),
            worktrees.branches()
        ),
        (vec![expected], vec![], vec![])
    );
}

#[test]
fn it_should_block_a_task_merged_outside_whose_worktree_has_uncommitted_files() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let earlier = Task {
        updated_at: now() - chrono::Duration::hours(1),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = Arc::new(InMemoryWorktreeRepository::with(
        Worktree::for_task(&slug(), "main"),
        1,
        1,
    ));
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's worktree has 1 uncommitted file(s) that would be lost; commit or \
             delete them, then close again"
                .to_string(),
        ),
        updated_at: now(),
        ..read_as(earlier, merged_pr())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_block_a_task_merged_outside_whose_branch_has_moved_past_the_pull_request() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let earlier = Task {
        updated_at: now() - chrono::Duration::hours(1),
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&earlier));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 2)
            .at_head("9e8d7c6b5a4f"),
    );
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );
    let expected = Task {
        blocked: Some(
            "the task's branch is at 9e8d7c6 but its pull request at 3f2a1c0: commits on \
             it would be lost; push or drop them, then close again"
                .to_string(),
        ),
        updated_at: now(),
        ..read_as(earlier, merged_pr())
    };

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(expected.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![expected], vec![slug()])
    );
}

#[test]
fn it_should_leave_a_task_outside_review_and_merging_unwatched() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &solo());
    let revising = Task {
        phase: Phase::Revise,
        ..reviewing()
    };
    let tasks = task_repository(&dir, std::slice::from_ref(&revising));
    let pull_requests = Arc::new(FakePullRequestRepository::with_review(
        &slug(),
        merged_pr().into(),
    ));
    let worktrees = clean_worktree();
    let api = api_over(
        &dir,
        Ports {
            worktrees: worktrees.clone(),
            pull_requests,
            ..ports(&dir)
        },
    );

    let response = api.execute(&here(&dir), Command::Watch { task: task() });

    assert_eq!(response, replied(revising.clone()));
    assert_eq!(
        (tasks.list().unwrap(), worktrees.branches()),
        (vec![revising], vec![slug()])
    );
}

/// The factory of the repository in `dir`, with nothing outside its files:
/// no worktree, no pull request, and every check passes.
fn api(dir: &TestFactoryDir) -> Api {
    api_over(dir, ports(dir))
}

fn attach(name: &str, media_type: &str) -> Command {
    Command::Attach {
        task: task(),
        name: name.to_string(),
        media_type: media_type.to_string(),
        content: image(),
    }
}

fn detach(name: &str) -> Command {
    Command::Detach {
        task: task(),
        name: name.to_string(),
    }
}

/// A PNG's signature: an image, as far as the factory looks.
fn image() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G']
}

fn attachment(number: u32, given: &str, media_type: MediaType) -> Attachment {
    Attachment {
        name: AttachmentName::numbered(number, given, media_type),
        bytes: 4,
    }
}

/// Stores `given` as the task's next attachment, as if attached before.
fn attached(attachments: &FileAttachmentRepository, given: &str, media_type: MediaType) {
    let number = attachments.list(&slug()).unwrap().len() as u32 + 1;
    attachments
        .insert(
            &slug(),
            &attachment(number, given, media_type),
            &ImageBytes::new(image()).unwrap(),
        )
        .unwrap();
}

/// The attachments of each task a reply shows.
fn attachments_of(reply: Result<Reply, ApiError>) -> Vec<Option<Vec<AttachmentView>>> {
    match reply.unwrap() {
        Reply::Task(view) => vec![view.attachments],
        Reply::Tasks(list) => list
            .tasks
            .into_iter()
            .map(|view| view.attachments)
            .collect(),
        other => panic!("not a task: {other:?}"),
    }
}

/// Where the task's attachment `name` is stored, as views show it.
fn attached_at(dir: &TestFactoryDir, name: &str) -> String {
    dir.paths()
        .attachments_dir(&slug())
        .join(name)
        .display()
        .to_string()
}

fn api_over(dir: &TestFactoryDir, ports: Ports) -> Api {
    Api::over(Arc::new(TestWiring::new(
        dir.home(),
        dir.paths().root(),
        ports,
    )))
}

/// A factory whose home is `home`, called from where no repository is.
fn outside(home: &Path) -> Api {
    Api::over(Arc::new(TestWiring::new(
        home,
        home.join("no-repository"),
        Ports::fake(clock(), home.join("playbooks")),
    )))
}

/// A factory whose task's worktree has 3 uncommitted files.
fn with_uncommitted_work(dir: &TestFactoryDir) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            3,
            0,
        )),
        ..ports(dir)
    }
}

fn work_would_be_lost() -> ApiError {
    ApiError::new(
        ErrorCode::WorkWouldBeLost,
        "the task's worktree has 3 uncommitted file(s) that would be lost; commit them or pass \
         --force",
    )
}

/// The task, as the supervisor of the project's agents names it.
fn supervised_task() -> SupervisedTask {
    SupervisedTask {
        project: PROJECT.to_string(),
        task: SLUG.to_string(),
    }
}

fn ports(dir: &TestFactoryDir) -> Ports {
    Ports::fake(clock(), dir.playbooks_dir())
}

fn here(dir: &TestFactoryDir) -> ProjectSelector {
    ProjectSelector::directory(dir.paths().root())
}

fn nowhere(home: &Path) -> ProjectSelector {
    ProjectSelector::directory(home)
}

fn task() -> String {
    SLUG.to_string()
}

fn check(name: &str, detail: &str) -> GateCheckView {
    GateCheckView {
        name: name.to_string(),
        passed: true,
        detail: detail.to_string(),
    }
}

/// Runs the task, as the server's scheduler does.
fn run(api: &Api, dir: &TestFactoryDir) -> Result<TaskRun, ApiError> {
    let services = api.open(&here(dir))?;
    Ok(services.runner.run(&slug(), &SilentObserver)?)
}

fn result_line(cost_usd: f64) -> String {
    format!(
        "{{\"type\":\"result\",\"total_cost_usd\":{cost_usd},\"usage\":{{\"output_tokens\":1,\"cache_creation_input_tokens\":1}}}}\n"
    )
}

fn spent(cost_micros: u64, seconds: u64) -> PhaseUsage {
    PhaseUsage {
        cost_micros,
        seconds,
    }
}

/// A task stored before usage was.
fn unrecorded() -> Task {
    Task {
        usage: None,
        ..some_task()
    }
}

/// The agent log of a session of the task, and its end in the factory log
/// when it has one.
fn logged_session(dir: &TestFactoryDir, name: &str, content: &str, seconds: Option<u64>) {
    let logs = dir.paths().agent_logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
    if let Some(seconds) = seconds {
        let entry = TaskLogEntry {
            at: now(),
            phase: SessionStart::from_log_name(name).unwrap().phase,
            event: TaskLogEvent::SessionEnded {
                log: name.to_string(),
                ended: "the agent ended".to_string(),
                seconds,
            },
        };
        task_log_repository(dir).append(&slug(), &entry).unwrap();
    }
}

fn an_hour_later() -> Arc<FixedClock> {
    Arc::new(FixedClock::new(now() + chrono::Duration::hours(1)))
}

fn in_worktree(phase: Phase) -> Task {
    Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        ..task_in(phase)
    }
}

/// A task in `phase`, in its worktree, whose next failed round blocks it.
fn at_its_last_round(phase: Phase) -> Task {
    Task {
        failed_gates: phase.round_cap().unwrap(),
        ..in_worktree(phase)
    }
}

/// An agent that writes its log, reports `outcome` as `factory report`
/// does, and ends.
fn reports(tasks: Arc<FileTaskRepository>, outcome: Outcome) -> AgentScript {
    Box::new(move |session| {
        writes_its_log(session);
        outcome_reporter(&tasks, an_hour_later())
            .report(&session.slug, outcome, None, None)
            .unwrap();
        AgentExit::Completed
    })
}

/// An agent that writes its log and ends as `exit` says, having reported
/// nothing.
fn ends(exit: AgentExit) -> AgentScript {
    Box::new(move |session| {
        writes_its_log(session);
        exit
    })
}

/// What every agent leaves, as the real one does.
fn writes_its_log(session: &AgentSession) {
    std::fs::create_dir_all(session.log.parent().unwrap()).unwrap();
    std::fs::write(&session.log, "{}\n").unwrap();
}

/// Every entry of a timeline.
fn entries(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    TimelineView::try_from(reply.unwrap()).unwrap().entries
}

/// The events of a timeline's history entries, in order.
fn history_events(reply: Result<Reply, ApiError>) -> Vec<String> {
    entries(reply)
        .into_iter()
        .filter_map(|entry| match entry {
            TimelineEntryView::History { event, .. } => Some(event),
            _ => None,
        })
        .collect()
}

/// The gate rounds of a timeline.
fn gates(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    entries(reply)
        .into_iter()
        .filter(|entry| matches!(entry, TimelineEntryView::Gate { .. }))
        .collect()
}

/// A factory an hour after its tasks were made, whose task's worktree is a
/// commit ahead of main and whose checks run as `checks` says.
fn checking(dir: &TestFactoryDir, checks: FakeCheckRunner) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        checks: Arc::new(checks),
        ..Ports::fake(an_hour_later(), dir.playbooks_dir())
    }
}

/// The building session that started when the task was made, as the
/// timeline shows it with no end recorded.
fn building_session(usage: Option<SessionUsageView>) -> TimelineEntryView {
    TimelineEntryView::Session {
        at: AT.to_string(),
        phase: "building".to_string(),
        log: "20260101T000000Z-building.jsonl".to_string(),
        ended: None,
        seconds: None,
        outcome: None,
        usage,
    }
}

/// The sessions of a timeline.
fn sessions(reply: Result<Reply, ApiError>) -> Vec<TimelineEntryView> {
    entries(reply)
        .into_iter()
        .filter(|entry| matches!(entry, TimelineEntryView::Session { .. }))
        .collect()
}

fn history(event: &str, from: &str, to: &str, note: Option<&str>) -> TimelineEntryView {
    TimelineEntryView::History {
        at: AT.to_string(),
        phase: from.to_string(),
        event: event.to_string(),
        from: from.to_string(),
        to: to.to_string(),
        note: note.map(String::from),
        details: None,
    }
}

fn log_file(dir: &TestFactoryDir, name: &str, content: &str) {
    let logs = dir.paths().agent_logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
}

/// A file directly in the task's logs folder, where no session logs.
fn file_in_logs(dir: &TestFactoryDir, name: &str, content: &str) {
    let logs = dir.paths().logs_dir(&slug());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join(name), content).unwrap();
}

fn save(home: &Path, project: &str, tasks: &[Task]) {
    let repository = FileTaskRepository::new(FactoryPaths::at("/code", home.join(project)));
    tasks.iter().for_each(|task| repository.save(task).unwrap());
}

/// The names of the files directly in `dir`, without its folders.
fn files_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// A history entry, `seconds` after the tasks were made, recording that an
/// agent started on the task in building.
fn agent_started_at(seconds: i64) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: "agent started".to_string(),
        from: Phase::Building,
        to: Phase::Building,
        note: None,
    }
}

/// A planning task, entered as the tasks were made, whose agent stopped
/// for a human 10 minutes later.
fn waiting_on_a_human() -> Task {
    Task {
        blocked: Some("which format?".to_string()),
        history: [
            some_task().history,
            vec![
                happened_at(0, "started", Phase::Backlog, Phase::Planning),
                happened_at(600, "needs-human", Phase::Planning, Phase::Planning),
            ],
        ]
        .concat(),
        ..task_in(Phase::Planning)
    }
}

/// The history of a task approved into building as the tasks were made,
/// followed by `entries`.
fn building_with(entries: Vec<HistoryEntry>) -> Vec<HistoryEntry> {
    [
        some_task().history,
        vec![happened_at(
            0,
            "approved",
            Phase::ReadyToBuild,
            Phase::Building,
        )],
        entries,
    ]
    .concat()
}

/// A config whose plans go in `openspec/changes/<task>`.
fn with_plan_folder() -> FactoryConfig {
    FactoryConfig {
        planning: PhaseConfig {
            plan: Some("openspec/changes/{task}".to_string()),
            ..PhaseConfig::default()
        },
        ..some_config()
    }
}

/// Adds to the config of the project whose home is `project_home` that its
/// plans go in `openspec/changes/<task>`.
fn declare_plan_folder(project_home: &Path) {
    let config = project_home.join("config.toml");
    let declared = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        config,
        format!("{declared}[planning]\nplan = \"openspec/changes/{{task}}\"\n"),
    )
    .unwrap();
}

/// Writes `content` as the `tasks.md` of the task's plan in `worktree`.
fn write_task_list(worktree: &Path, content: &str) {
    let plan = worktree.join("openspec/changes/add-due-dates");
    std::fs::create_dir_all(&plan).unwrap();
    std::fs::write(plan.join("tasks.md"), content).unwrap();
}

fn in_its_worktree(worktree: &Path, phase: Phase) -> Task {
    Task {
        worktree_path: Some(worktree.display().to_string()),
        ..task_in(phase)
    }
}

/// The reply of a list of one idle task, shown as `view`.
fn listed(view: TaskView) -> Result<Reply, ApiError> {
    Ok(Reply::Tasks(TaskListView {
        tasks: vec![view],
        waiting_only: false,
    }))
}

fn phase_clock(seconds: u64, since: Option<&str>) -> PhaseClockView {
    PhaseClockView {
        seconds,
        since: since.map(String::from),
    }
}

/// A history entry, `seconds` after the tasks were made, recording `event`
/// moving the task from `from` to `to`.
fn happened_at(seconds: i64, event: &str, from: Phase, to: Phase) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: event.to_string(),
        from,
        to,
        note: None,
    }
}

/// A history entry, `seconds` after the tasks were made, recording that an
/// agent reported `outcome` in building.
fn reported_at(seconds: i64, outcome: Outcome) -> HistoryEntry {
    HistoryEntry {
        details: None,
        at: now() + chrono::Duration::seconds(seconds),
        event: format!("reported {outcome}"),
        from: Phase::Building,
        to: Phase::Building,
        note: None,
    }
}

/// Logs that the building session logging to `log` ended as `ended`,
/// `seconds` after the tasks were made and `ran` seconds after it started.
fn session_ended(dir: &TestFactoryDir, seconds: i64, log: &str, ended: &str, ran: u64) {
    let at = now() + chrono::Duration::seconds(seconds);
    task_log_repository(dir)
        .append(
            &slug(),
            &TaskLogEntry {
                at,
                phase: Phase::Building,
                event: TaskLogEvent::SessionEnded {
                    log: log.to_string(),
                    ended: ended.to_string(),
                    seconds: ran,
                },
            },
        )
        .unwrap();
}

/// A route a person forced to human, with no reason given.
fn forced_by_a_person() -> Route {
    Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::ForcedByPerson { reason: None }],
        set_by_person: true,
        basis: RouteBasis::default(),
    }
}

/// A config whose pull requests merge alone up to `limit`, unless they
/// touch `human_paths`.
fn merging_alone(limit: AutoMerge, human_paths: &[&str]) -> FactoryConfig {
    FactoryConfig {
        review: ReviewConfig {
            auto_merge: limit,
            human_paths: human_paths
                .iter()
                .map(|glob| HumanPath::new(*glob).unwrap())
                .collect(),
            ..ReviewConfig::default()
        },
        ..some_config()
    }
}

fn route_command(route: &str) -> Command {
    Command::Route {
        task: task(),
        route: route.to_string(),
        reason: None,
    }
}

fn numbered(task: Task, number: u32) -> Task {
    task.with_number(TaskNumber::new(number).unwrap())
}

fn unnumbered_task(slug: &str, minutes: i64) -> Task {
    Task {
        slug: TaskSlug::new(slug).unwrap(),
        created_at: now() + chrono::Duration::minutes(minutes),
        ..some_task()
    }
}

fn numbers_of(tasks: &FileTaskRepository) -> Vec<(String, Option<u32>)> {
    let mut found: Vec<(chrono::DateTime<chrono::Utc>, String, Option<u32>)> = tasks
        .list()
        .unwrap()
        .into_iter()
        .map(|task| {
            (
                task.created_at,
                task.slug.to_string(),
                task.number.map(|number| number.value()),
            )
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|(_, slug, number)| (slug, number))
        .collect()
}

fn new_one() -> Task {
    Task {
        slug: TaskSlug::new("new-one").unwrap(),
        ..some_task()
    }
}

fn add_command() -> Command {
    Command::Add {
        description: "Add due dates".to_string(),
        slug: Some("new-one".to_string()),
    }
}

/// A project with a playbook declared for every phase an agent works in.
fn declared() -> FactoryConfig {
    with_playbooks(some_config())
}

/// What `init` answers in a project already initialised with `declared`'s
/// base branch, missing `missing` to run tasks.
fn reinitialised(dir: &TestFactoryDir, missing: Vec<String>) -> Result<Reply, ApiError> {
    Ok(Reply::Init(InitView {
        created: false,
        base_branch: "main".to_string(),
        config_file: dir.paths().config_file().display().to_string(),
        readiness: ReadinessView {
            ready: missing.is_empty(),
            missing,
        },
    }))
}

/// The pull request of the task every run test uses.
const PULL_REQUEST: &str = "https://example.test/pr/1";

/// `declared`, whose publishing gate also asks CI.
fn ci_checked() -> FactoryConfig {
    FactoryConfig {
        publishing: PhaseConfig::with_playbook("pr-with-evidence")
            .with_check("ci green", "gh pr checks {task}"),
        ..declared()
    }
}

/// A factory whose task's work is committed, a commit ahead of main, and
/// whose pull request is open on it, so that only the declared checks
/// decide a gate.
fn at_work(dir: &TestFactoryDir) -> Ports {
    Ports {
        worktrees: Arc::new(InMemoryWorktreeRepository::with(
            Worktree::for_task(&slug(), "main"),
            0,
            1,
        )),
        pull_requests: Arc::new(FakePullRequestRepository::with(
            &slug(),
            PullRequest {
                url: PULL_REQUEST.to_string(),
                state: PullRequestState::Open,
                head: FAKE_HEAD.to_string(),
            },
        )),
        ..ports(dir)
    }
}

/// A factory whose watches read the task's pull request from `reviews`,
/// its worktree at the pull request's head.
fn watching(dir: &TestFactoryDir, reviews: Arc<FakePullRequestRepository>) -> Ports {
    Ports {
        worktrees: Arc::new(
            InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
                .at_head(REVIEW_HEAD),
        ),
        pull_requests: reviews,
        ..ports(dir)
    }
}

/// An agent that reports an outcome and leaves acting on it to the
/// factory, as the phase skills tell it to.
fn reports_as_told(
    tasks: Arc<FileTaskRepository>,
    outcome: Outcome,
    reason: Option<&'static str>,
) -> AgentScript {
    Box::new(move |session| {
        outcome_reporter(&tasks, clock())
            .report(&session.slug, outcome, reason.map(String::from), None)
            .unwrap();
        AgentExit::Completed
    })
}

/// An agent that reports done and then advances the task by hand, with
/// `factory advance` on the factory `ports` make, which leaves the factory
/// nothing to act on.
fn advances_by_hand(
    dir: &TestFactoryDir,
    tasks: Arc<FileTaskRepository>,
    ports: Ports,
) -> AgentScript {
    let (api, here) = (api_over(dir, ports), here(dir));
    Box::new(move |session| {
        outcome_reporter(&tasks, clock())
            .report(&session.slug, Outcome::Done, None, None)
            .unwrap();
        api.execute(
            &here,
            Command::Advance {
                task: session.slug.to_string(),
            },
        )
        .unwrap();
        AgentExit::Completed
    })
}

/// A revise agent that records an outcome for every comment of its
/// round and reports done with a low risk; meanwhile its pull request
/// is merged on GitHub.
fn revises(
    dir: &TestFactoryDir,
    tasks: Arc<FileTaskRepository>,
    reviews: Arc<FakePullRequestRepository>,
) -> AgentScript {
    let comments = FileCommentRepository::new(dir.paths());
    Box::new(move |session| {
        for comment in comments.list(&session.slug).unwrap() {
            let answered = ReviewComment {
                outcome: Some(CommentOutcome {
                    kind: CommentOutcomeKind::Done,
                    note: "renamed".to_string(),
                    finding: None,
                    question: None,
                    follow_up: None,
                    reply: None,
                    at: now(),
                }),
                ..comment
            };
            comments.save(&session.slug, &answered).unwrap();
        }
        let risk = RiskReport {
            complexity: Complexity::Low,
            reason: "a rename".to_string(),
            deploy_steps: false,
            manual_rollback: false,
        };
        outcome_reporter(&tasks, clock())
            .report(&session.slug, Outcome::Done, None, Some(risk))
            .unwrap();
        let merged = PullRequestReview {
            pull_request: PullRequest {
                state: PullRequestState::Merged,
                ..some_review().pull_request
            },
            ..some_review()
        };
        reviews.change_review(&session.slug, merged);
        AgentExit::Completed
    })
}

/// A comment of alice on the pull request, waiting for an outcome.
fn alices_comment(id: &str) -> ReviewComment {
    ReviewComment {
        id: CommentId::new(id).unwrap(),
        author: CommentAuthor {
            login: "alice".to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "rename this".to_string(),
        created_at: now(),
        from_factory: false,
        round: None,
        outcome: None,
    }
}

/// The auto route a person set on the head of the task's pull request.
fn auto_route() -> Route {
    Route {
        kind: RouteKind::Auto,
        reasons: vec![],
        set_by_person: true,
        basis: RouteBasis {
            head: REVIEW_HEAD.to_string(),
            reports: 0,
            ..RouteBasis::default()
        },
    }
}

/// The route the factory decides for a pull request in a project whose
/// `auto_merge` is `never`, as the tests' is.
fn never_merges_alone() -> Route {
    Route {
        kind: RouteKind::Human,
        reasons: vec![RouteReason::AutoMergeNever],
        set_by_person: false,
        basis: RouteBasis {
            head: REVIEW_HEAD.to_string(),
            reports: 0,
            ..RouteBasis::default()
        },
    }
}

/// The history events of `after` that `before` did not have.
fn events_since(before: &Task, after: &Task) -> Vec<String> {
    after.history[before.history.len()..]
        .iter()
        .map(|entry| entry.event.clone())
        .collect()
}

/// When the usage limit of the tests resets.
fn resets_at() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-04T19:30:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn agent_started(task: Task, phase: Phase) -> Task {
    after(task, "agent started", phase, phase, None)
}

/// The task after an agent reported done in a phase and its gate passed.
fn passed(task: Task, from: Phase, to: Phase) -> Task {
    let reported = after(agent_started(task, from), "reported done", from, from, None);
    Task {
        phase: to,
        ..after(reported, "done", from, to, None)
    }
}

/// The task after an agent reported done in a phase and its gate failed
/// on the declared check.
fn gate_failed(task: Task, phase: Phase) -> Task {
    let reported = after(
        agent_started(task, phase),
        "reported done",
        phase,
        phase,
        None,
    );
    after(reported, "gate failed", phase, phase, Some("ci green"))
}

/// The log of the session a run starts in `phase` when the task was made.
fn session_log(dir: &TestFactoryDir, phase: Phase) -> PathBuf {
    dir.paths()
        .agent_logs_dir(&slug())
        .join(format!("20260101T000000Z-{phase}.jsonl"))
}

fn phase_run(dir: &TestFactoryDir, phase: Phase, exit: AgentExit, task: &Task) -> PhaseRun {
    PhaseRun {
        phase,
        exit: Some(exit),
        log: Some(session_log(dir, phase)),
        task: task.clone(),
    }
}

/// What identifies a session the factory started, without the text of
/// its prompt.
type Started = (Phase, PathBuf, PathBuf, Vec<String>, Duration, PathBuf);

fn started(agents: &InMemoryAgentRunner) -> Vec<Started> {
    agents
        .sessions()
        .into_iter()
        .map(|session| {
            (
                session.phase,
                session.worktree,
                session.task_dir,
                session.allowed_tools,
                session.timeout,
                session.log,
            )
        })
        .collect()
}

fn session(dir: &TestFactoryDir, phase: Phase) -> Started {
    let allowed = [
        "Read",
        "Edit",
        "Write",
        "Glob",
        "Grep",
        "Bash(git *)",
        "Bash(gh *)",
        "Bash(factory *)",
        "Bash(openspec *)",
        "Bash(cargo *)",
    ];
    (
        phase,
        PathBuf::from("/worktrees/add-due-dates"),
        dir.paths().task_dir(&slug()),
        allowed.map(String::from).to_vec(),
        Duration::from_secs(3600),
        session_log(dir, phase),
    )
}

/// A server Claude Code defines under `name`.
fn mcp_server(name: &str) -> McpServer {
    McpServer {
        name: name.to_string(),
        definition: serde_json::json!({"command": "npx", "args": [name]}),
    }
}

/// The settings a session ran with: model, effort, timeout, allowed
/// tools, tools and MCP servers.
type Settings = (
    Option<String>,
    Option<String>,
    Duration,
    Vec<String>,
    Option<Vec<String>>,
    Option<Vec<McpServer>>,
);

fn settings_of(agents: &InMemoryAgentRunner) -> Vec<(Phase, Settings)> {
    agents
        .sessions()
        .into_iter()
        .map(|session| {
            (
                session.phase,
                (
                    session.model,
                    session.effort,
                    session.timeout,
                    session.allowed_tools,
                    session.tools,
                    session.mcp_servers,
                ),
            )
        })
        .collect()
}

/// The settings of a session that sets no tools.
fn settings(
    model: Option<&str>,
    effort: Option<&str>,
    minutes: u64,
    allowed_tools: Vec<String>,
    mcp_servers: Option<Vec<McpServer>>,
) -> Settings {
    (
        model.map(String::from),
        effort.map(String::from),
        Duration::from_secs(minutes * 60),
        allowed_tools,
        None,
        mcp_servers,
    )
}

/// A machine where, once a session ran, the task is cancelled just as
/// the run looks for its worktree for the next one, which the cancel
/// detached.
struct CancelledOnceASessionRan {
    agents: InMemoryAgentRunner,
    tasks: Arc<FileTaskRepository>,
}

impl AgentRunner for CancelledOnceASessionRan {
    fn check(&self) -> anyhow::Result<()> {
        self.agents.check()
    }

    fn run(&self, session: &AgentSession) -> anyhow::Result<AgentExit> {
        self.agents.run(session)
    }

    fn finds_worktree(&self, session: &AgentSession) -> bool {
        if self.agents.sessions().is_empty() {
            return true;
        }
        let task = self.tasks.find(&session.slug).unwrap().unwrap();
        self.tasks.save(&task.cancel(now()).unwrap()).unwrap();
        false
    }
}

/// A Claude Code MCP config where `server` is gone once it was first
/// looked up, as when someone removes it while the factory gets ready.
struct GoneOnceSeen {
    server: McpServer,
    seen: std::sync::atomic::AtomicBool,
}

impl McpServerRepository for GoneOnceSeen {
    fn find(&self, name: &str) -> anyhow::Result<Option<McpServer>> {
        let seen = self.seen.swap(true, std::sync::atomic::Ordering::SeqCst);
        Ok(Some(self.server.clone()).filter(|server| !seen && server.name == name))
    }
}

/// The reply of a watch, a run or another command that shows the task as
/// saved.
fn replied(task: Task) -> Result<Reply, ApiError> {
    Ok(Reply::Task(TaskView::from(task)))
}

/// What a watch test changes of the pull request every watch test reads.
#[derive(Clone)]
struct ReviewPr {
    state: PullRequestState,
    mergeability: Mergeability,
    behind_base: u32,
    checks: ChecksState,
    files: Vec<String>,
    labels: Vec<String>,
    decisions: Vec<ReviewDecision>,
    comments: Vec<ReviewComment>,
    check_runs: Vec<CiCheck>,
}

impl From<ReviewPr> for PullRequestReview {
    fn from(pr: ReviewPr) -> Self {
        let review = some_review();
        PullRequestReview {
            pull_request: PullRequest {
                state: pr.state,
                ..review.pull_request
            },
            mergeability: pr.mergeability,
            behind_base: pr.behind_base,
            checks: pr.checks,
            files: pr.files,
            labels: pr.labels,
            decisions: pr.decisions,
            comments: pr.comments,
            check_runs: pr.check_runs,
            ..review
        }
    }
}

/// An open, green, mergeable pull request, labelled `route:auto`.
fn auto_review() -> ReviewPr {
    ReviewPr {
        state: PullRequestState::Open,
        mergeability: Mergeability::Mergeable,
        behind_base: 0,
        checks: ChecksState::Passed,
        files: vec!["src/todo.rs".to_string()],
        labels: vec!["route:auto".to_string()],
        decisions: vec![],
        comments: vec![],
        check_runs: vec![],
    }
}

fn human_review() -> ReviewPr {
    ReviewPr {
        labels: vec!["route:human".to_string()],
        ..auto_review()
    }
}

/// What a route decided on the pull request every watch test reads is
/// based on, the task reported once.
fn basis() -> RouteBasis {
    RouteBasis {
        head: REVIEW_HEAD.to_string(),
        reports: 1,
        ..RouteBasis::default()
    }
}

/// The auto route the factory decides for the task every watch test uses.
fn decided_auto() -> Route {
    Route {
        kind: RouteKind::Auto,
        reasons: vec![],
        set_by_person: false,
        basis: basis(),
    }
}

/// What a watch reads of `auto_review`: open, no decision, up to date, no
/// check runs.
fn open_status() -> PullRequestStatus {
    PullRequestStatus::of(&auto_review().into())
}

fn ci_check(name: &str, result: CheckResult) -> CiCheck {
    CiCheck {
        name: name.to_string(),
        result,
    }
}

/// The task as a watch that read `pr` leaves its status.
fn read_as(task: Task, pr: ReviewPr) -> Task {
    Task {
        pull_request_status: Some(PullRequestStatus::of(&pr.into())),
        ..task
    }
}

fn merged_pr() -> ReviewPr {
    ReviewPr {
        state: PullRequestState::Merged,
        ..auto_review()
    }
}

fn approved_pr() -> ReviewPr {
    ReviewPr {
        decisions: vec![approval("alice", false, REVIEW_HEAD)],
        ..human_review()
    }
}

fn behind_pr() -> ReviewPr {
    ReviewPr {
        behind_base: 2,
        ..auto_review()
    }
}

/// A task in review, in its worktree, reported low, on route auto
/// decided on the pull request every watch test reads.
fn reviewing() -> Task {
    Task {
        worktree_path: Some("/worktrees/add-due-dates".to_string()),
        reported_risks: vec![reported_risk(Complexity::Low)],
        route: Some(decided_auto()),
        pull_request_status: Some(open_status()),
        ..task_in(Phase::Review)
    }
}

fn human_reviewing() -> Task {
    Task {
        route: Some(Route {
            kind: RouteKind::Human,
            reasons: vec![RouteReason::ForcedByPerson { reason: None }],
            set_by_person: true,
            basis: basis(),
        }),
        ..reviewing()
    }
}

/// A project whose pull requests merge alone, squashed.
fn solo() -> FactoryConfig {
    FactoryConfig {
        review: ReviewConfig {
            auto_merge: AutoMerge::High,
            ..ReviewConfig::default()
        },
        merging: MergingConfig {
            method: Some(MergeMethod::Squash),
        },
        ..some_config()
    }
}

/// The task's clean worktree, its branch at the pull request's head.
fn clean_worktree() -> Arc<InMemoryWorktreeRepository> {
    Arc::new(
        InMemoryWorktreeRepository::with(Worktree::for_task(&slug(), "main"), 0, 1)
            .at_head(REVIEW_HEAD),
    )
}

fn stored_comments(dir: &TestFactoryDir) -> Vec<ReviewComment> {
    FileCommentRepository::new(dir.paths())
        .list(&slug())
        .unwrap()
}

/// A comment as a watch reads it: no outcome, round or reply.
fn observed(id: &str, login: &str) -> ReviewComment {
    ReviewComment {
        id: CommentId::new(id).unwrap(),
        author: CommentAuthor {
            login: login.to_string(),
            bot: false,
        },
        path: None,
        line: None,
        body: "rename this".to_string(),
        created_at: now(),
        from_factory: false,
        round: None,
        outcome: None,
    }
}

fn answered(id: &str) -> ReviewComment {
    observed(id, "alice").handed_to(1).answered(CommentOutcome {
        kind: CommentOutcomeKind::Done,
        note: "renamed".to_string(),
        finding: None,
        question: None,
        follow_up: None,
        reply: None,
        at: now(),
    })
}

/// A comment answered in round 1 as a finding.
fn answered_with_finding(id: &str, finding: &str) -> ReviewComment {
    observed(id, "alice").handed_to(1).answered(CommentOutcome {
        kind: CommentOutcomeKind::Finding,
        note: "left to a person".to_string(),
        finding: Some(FindingId::new(finding).unwrap()),
        question: None,
        follow_up: None,
        reply: None,
        at: now(),
    })
}

fn approval(login: &str, bot: bool, commit: &str) -> ReviewDecision {
    decision(login, bot, ReviewDecisionKind::Approved, commit, 0)
}

/// A submitted review `minutes` after the tasks were made.
fn decision(
    login: &str,
    bot: bool,
    kind: ReviewDecisionKind,
    commit: &str,
    minutes: i64,
) -> ReviewDecision {
    ReviewDecision {
        author: CommentAuthor {
            login: login.to_string(),
            bot,
        },
        kind,
        commit: commit.to_string(),
        at: now() + chrono::Duration::minutes(minutes),
    }
}

/// The task moved to revise for its next round.
fn revised(task: Task, said: &str, reasons: Vec<ReviseReason>) -> Task {
    let rounds = task.revise_rounds + 1;
    let round = task.revise_round + 1;
    Task {
        phase: Phase::Revise,
        revise_rounds: rounds,
        revise_round: round,
        revise_reasons: reasons,
        note: Some(said.to_string()),
        ..after(task, "revise", Phase::Review, Phase::Revise, Some(said))
    }
}

/// The task moved to merging as ready.
fn ready(task: Task, note: &str) -> Task {
    Task {
        phase: Phase::Merging,
        ..after(
            task,
            "ready to merge",
            Phase::Review,
            Phase::Merging,
            Some(note),
        )
    }
}

/// The task merged by the factory with `method`, its worktree gone.
/// Merged by the factory: the task shows its pull request merged,
/// whatever the watch read before merging.
fn merged(task: Task, note: &str, method: &str) -> Task {
    Task {
        phase: Phase::Closed,
        worktree_path: None,
        ..after(
            ready(task, note).with_pull_request_state(PullRequestState::Merged),
            "merged",
            Phase::Merging,
            Phase::Closed,
            Some(method),
        )
    }
}
