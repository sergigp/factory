use crate::api::query::Query;
use crate::api::reply::Reply;
use crate::infrastructure::shared::factory_paths::TestFactoryDir;
use crate::test_support::{config_repository, some_config};
use crate::views::config_view::ConfigView;

use super::support::*;

#[test]
fn it_should_show_the_configuration_in_effect() {
    let dir = TestFactoryDir::new();
    config_repository(&dir, &some_config());

    let response = api(&dir).query(&here(&dir), Query::Config);

    assert_eq!(response, Ok(Reply::Config(ConfigView::from(some_config()))));
}
