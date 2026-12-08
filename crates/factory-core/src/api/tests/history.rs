use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::domain::task::phase::Phase;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{after, some_task, task_repository};
use crate::views::history_view::HistoryView;

use super::support::*;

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
