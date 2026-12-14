use std::io::Write;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::sync::Arc;

use super::error::CliError;
use anyhow::Context;
use factory_core::api::Api;
use factory_core::api::error::ApiError;
use factory_core::api::project_selector::ProjectSelector;
use factory_core::domain::services::task_finder::TaskFinderApi;
use factory_core::domain::shared::error_code::ErrorCode;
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

/// Runs `command` holding a heavy-work slot, saying on `waiting` first if
/// none is free, and answers with the status it exited with.
pub fn run(
    services: &Services,
    task: String,
    command: &[String],
    waiting: &mut dyn Write,
) -> Result<u8, CliError> {
    let slug = TaskSlug::new(task)?;
    services.finder.find(&slug).map_err(ApiError::from)?;
    let _slot = match services.heavy_slots.try_acquire()? {
        Some(slot) => slot,
        None => {
            writeln!(waiting, "waiting for a heavy-work slot").map_err(anyhow::Error::from)?;
            services.heavy_slots.acquire(&slug)?
        }
    };
    execute(command)
}

/// Runs the program here, with this command's input and output.
fn execute(command: &[String]) -> Result<u8, CliError> {
    let (program, args) = command
        .split_first()
        .ok_or_else(|| CliError::new(ErrorCode::InvalidInput, "no command to run"))?;
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("could not run '{program}'"))?;
    // A program a signal ended has no status: the shell's 128 + signal.
    let code = status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or_default());
    Ok(u8::try_from(code).unwrap_or(1))
}

#[cfg(test)]
mod tests {
    // The tests that run a command are in tests/heavy_work.rs: spawning
    // here, a fork would briefly hold another test's slot lock.
    use super::*;
    use crate::cli::test_support::{ports, task_in, task_repository};
    use factory_core::domain::task::phase::Phase;
    use factory_core::infrastructure::shared::factory_paths::TestFactoryDir;
    use factory_core::wiring::TestWiring;

    #[test]
    fn it_should_fail_to_run_if_the_task_is_missing() {
        let dir = TestFactoryDir::new();
        let services = services(&dir);
        let marker = dir.paths().root().join("ran");

        let exit = run(
            &services,
            "nope".to_string(),
            &sh(&format!("touch {}", marker.display())),
            &mut Vec::new(),
        );

        assert_eq!(
            exit.map_err(|error| error.code),
            Err(CliError::new(ErrorCode::NotFound, "").code)
        );
        assert!(!marker.exists());
    }

    fn services(dir: &TestFactoryDir) -> Services {
        task_repository(dir, &[task_in(Phase::Verification)]);
        let wiring = TestWiring::new(dir.home(), dir.paths().root(), ports(dir));
        Services::open(&wiring, dir.paths().root()).unwrap()
    }

    fn sh(script: &str) -> Vec<String> {
        ["sh", "-c", script].map(String::from).to_vec()
    }
}
