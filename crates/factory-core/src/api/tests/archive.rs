use crate::api::command::Command;
use crate::api::error::ApiError;
use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::shared::error_code::ErrorCode;
use crate::domain::task::phase::Phase;
use crate::domain::task::task::Task;
use crate::domain::task::task_description::TaskDescription;
use crate::domain::task::task_number::TaskNumber;
use crate::domain::task::task_slug::TaskSlug;
use crate::domain::task::task_title::TaskTitle;
use crate::domain::task::task_usage::TaskUsage;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{
    SLUG, config_repository, ended, idle, now, slug, some_config, some_task, task_in,
    task_repository,
};
use crate::views::archive_stats_view::{ArchiveStatsView, CostByPhaseView};
use crate::views::archive_view::{ArchiveCountsView, ArchiveView, ArchivedTaskView};
use crate::views::task_view::{TaskListView, TaskView};

use super::support::*;

#[test]
fn it_should_list_the_archived_tasks_newest_first() {
    let dir = TestFactoryDir::new();
    let merged = Task {
        number: Some(TaskNumber::new(12).unwrap()),
        title: Some(TaskTitle::new("Pin todos").unwrap()),
        pull_request_url: Some("https://github.com/o/r/pull/41".to_string()),
        ..ended("pin-todos", Phase::Closed, "merged", 9)
    };
    task_repository(
        &dir,
        &[
            ended("remote-sync", Phase::Cancelled, "cancelled", 10),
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
                    closed_at: "2025-12-23T00:00:00+00:00".to_string(),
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
                    closed_at: "2025-12-22T00:00:00+00:00".to_string(),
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
        ..ended("pin-todos", Phase::Closed, "merged", 9)
    };
    let unrecorded = Task {
        usage: None,
        ..ended("remote-sync", Phase::Cancelled, "cancelled", 10)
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
            costing("cheap", 5, 0, 9),
            costing("dear", 40, 0, 10),
            costing("older-middle", 12, 0, 12),
            costing("middle", 12, 0, 11),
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
            costing("short", 0, 600, 9),
            costing("long", 0, 11_400, 10),
            costing("middle", 0, 3_000, 11),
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
        &[ended("dropped", Phase::Closed, "pull request closed", 9)],
    );

    let response = api(&dir).query(&here(&dir), archive(None, None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![archived_task("dropped", "closed", 9)],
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
        &[ended(SLUG, Phase::Closed, "pull request closed", 9)],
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
            tasks: vec![archived_task(SLUG, "closed", 9)],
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
        ..ended("by-title", Phase::Closed, "closed", 10)
    };
    let unrelated = Task {
        description: TaskDescription::new("Remote sync").unwrap(),
        ..ended("unrelated", Phase::Cancelled, "cancelled", 10)
    };
    task_repository(
        &dir,
        &[
            ended("by-description", Phase::Cancelled, "cancelled", 9),
            titled_due,
            unrelated,
        ],
    );

    let response = api(&dir).query(&here(&dir), archive(Some(" DUE "), None, None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![
                archived_task("by-description", "cancelled", 9),
                ArchivedTaskView {
                    title: Some("Due dates".to_string()),
                    description: "Something else".to_string(),
                    ..archived_task("by-title", "merged", 10)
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
            ended("one", Phase::Cancelled, "cancelled", 9),
            ended("two", Phase::Closed, "closed", 9),
            ended("three", Phase::Closed, "closed", 10),
        ],
    );

    let response = api(&dir).query(&here(&dir), archive(None, Some("cancelled"), None, None));

    assert_eq!(
        response,
        Ok(Reply::Archive(ArchiveView {
            tasks: vec![archived_task("one", "cancelled", 9)],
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
            ended("newest", Phase::Closed, "closed", 8),
            ended("middle", Phase::Closed, "closed", 9),
            ended("oldest", Phase::Closed, "closed", 10),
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
                tasks: vec![archived_task("middle", "merged", 9)],
                counts,
                more: true,
                offset: 1,
                ..no_archive()
            })),
            Ok(Reply::Archive(ArchiveView {
                tasks: vec![archived_task("oldest", "merged", 10)],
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
    let three_days_ago = ended("three-days-ago", Phase::Cancelled, "cancelled", 3);
    let six_days_ago = ended("six-days-ago", Phase::Closed, "closed", 6);
    task_repository(
        &dir,
        &[
            ended("seven-days-ago", Phase::Cancelled, "cancelled", 7),
            six_days_ago.clone(),
            three_days_ago.clone(),
            today.clone(),
        ],
    );

    let response = api(&dir).query(&here(&dir), Query::List { waiting: false });

    assert_eq!(
        response,
        Ok(Reply::Tasks(TaskListView::all(vec![
            idle(six_days_ago),
            idle(three_days_ago),
            idle(today)
        ])))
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
