use std::net::SocketAddr;

use std::sync::Arc;

use super::error::CliError;
use factory_core::api::Api;
use factory_core::infrastructure::shared::factory_paths::factory_home;
use factory_core::wiring::MachineWiring;
use factory_server::listen_addresses::ListenAddresses;
use factory_server::server;
use factory_server::server_config::ServerConfig;

/// Serves the factory of this machine, and runs its agents, until the
/// server fails or is stopped, saying first where it listens. Stopping it
/// (SIGTERM, Ctrl-C) stops the agents at work.
pub fn run(listen: Vec<SocketAddr>, allow_all_interfaces: bool) -> Result<(), CliError> {
    let addresses = ListenAddresses::new(listen, allow_all_interfaces)?;
    let config = ServerConfig::find(&factory_home())?;
    let server = server::start_as_process(&addresses, &config, |agents| {
        Api::over(Arc::new(
            MachineWiring::hosting(agents.clone()).with_heavy_slots(config.heavy_slots),
        ))
    })?;
    server
        .addresses()
        .iter()
        .for_each(|address| println!("factory server listening on http://{address}"));
    Ok(server.wait()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_core::domain::shared::error_code::ErrorCode;

    #[test]
    fn it_should_fail_to_serve_on_every_interface() {
        let response = run(vec!["0.0.0.0:0".parse().unwrap()], false);

        assert_eq!(
            response,
            Err(CliError::new(
                ErrorCode::InvalidInput,
                "refusing to listen on every interface (0.0.0.0:0): listen on the machine's \
                 tailnet address instead (--listen <tailnet address>:0), or pass \
                 --allow-all-interfaces"
            ))
        );
    }
}
