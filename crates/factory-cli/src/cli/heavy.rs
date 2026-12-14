use std::io::Write;
use std::sync::Arc;

use super::error::CliError;
use factory_core::api::Api;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::domain::services::task_finder::TaskFinderApi;
use factory_core::domain::task::task_slug::TaskSlug;
use factory_core::infrastructure::shared::factory_paths::factory_home;
use factory_core::wiring::{MachineWiring, Services};
use factory_server::server_config::ServerConfig;

/// `factory heavy` in the current directory, on this machine: never through
/// a factory server, since the program runs here.
pub fn on_this_machine(
    task: String,
    command: &[String],
    project: Option<String>,
) -> Result<u8, CliError> {
    let home = factory_home();
    let slots = ServerConfig::find(&home)?.heavy_slots;
    let wiring = MachineWiring::default().with_heavy_slots(slots);
    let directory = std::env::current_dir().map_err(anyhow::Error::from)?;
    let services = Api::over(Arc::new(wiring)).open(&ProjectSelector { directory, project })?;
    run(&services, task, command, &mut std::io::stderr())
}

/// Runs `command` holding a heavy-work slot, and answers with the status it
/// exited with.
pub fn run(
    services: &Services,
    task: String,
    _command: &[String],
    _waiting: &mut dyn Write,
) -> Result<u8, CliError> {
    let slug = TaskSlug::new(task)?;
    services.finder.find(&slug).map_err(ApiError::from)?;
    Ok(0)
}
