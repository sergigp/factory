use std::net::SocketAddr;

use super::error::CliError;
use factory_core::api::Api;
use factory_server::listen_addresses::ListenAddresses;
use factory_server::server;

/// Serves the factory of this machine until the server fails or is
/// stopped, saying first where it listens.
pub fn run(listen: Vec<SocketAddr>, allow_all_interfaces: bool) -> Result<(), CliError> {
    let addresses = ListenAddresses::new(listen, allow_all_interfaces)?;
    let server = server::start(Api::new(), &addresses)?;
    server
        .addresses()
        .iter()
        .for_each(|address| println!("factory server listening on http://{address}"));
    Ok(server.wait()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_fail_to_serve_on_every_interface() {
        let response = run(vec!["0.0.0.0:0".parse().unwrap()], false);

        assert_eq!(
            response,
            Err(CliError::new(
                "invalid-input",
                "refusing to listen on every interface (0.0.0.0:0): listen on the machine's \
                 tailnet address instead (--listen <tailnet address>:0), or pass \
                 --allow-all-interfaces"
            ))
        );
    }
}
