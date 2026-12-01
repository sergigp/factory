//! The command line as the command tests use it: over a factory in a temp
//! directory. Every test seeds its own files and chooses its own fakes; the
//! client only reads what is in the directory.

use std::path::Path;
use std::sync::Arc;

use super::client::Client;
use super::in_process_transport::InProcessTransport;
use factory_core::api::Api;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
pub use factory_core::test_support::*;
use factory_core::wiring::{Ports, TestWiring};

/// The command line in the repository of `dir`, with nothing outside the
/// factory's files: no worktree, no pull request, and every check passes.
pub fn client(dir: &TestFactoryDir) -> Client {
    client_over(dir, ports(dir))
}

/// The command line in the repository of `dir`, over the fakes a test
/// observes or seeds.
pub fn client_over(dir: &TestFactoryDir, ports: Ports) -> Client {
    in_process(
        Api::over(Arc::new(TestWiring::new(
            dir.home(),
            dir.paths().root(),
            ports,
        ))),
        ProjectSelector::directory(dir.paths().root()),
    )
}

/// The command line in a directory that is no repository, in the factory
/// whose home is `home`, asked to act on `project`.
pub fn client_outside(home: &Path, project: Option<&str>) -> Client {
    in_process(
        api_outside(home),
        ProjectSelector {
            directory: home.to_path_buf(),
            project: project.map(String::from),
        },
    )
}

/// The factory whose home is `home`, where only `home/no-repository` is a
/// repository.
pub fn api_outside(home: &Path) -> Api {
    Api::over(Arc::new(TestWiring::new(
        home,
        home.join("no-repository"),
        Ports::fake(clock(), home.join("playbooks")),
    )))
}

/// The command line calling the API in this process, with no server.
fn in_process(api: Api, project: ProjectSelector) -> Client {
    Client::new(Box::new(InProcessTransport::new(api)), project)
}

/// Fakes with nothing in them, to override the ones a test cares about.
pub fn ports(dir: &TestFactoryDir) -> Ports {
    Ports::fake(clock(), dir.playbooks_dir())
}
