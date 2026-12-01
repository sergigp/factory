use std::net::SocketAddr;

use factory_core::domain::shared::errors::ValidationError;

/// Where the server listens when it is not told: this machine only.
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:7777";

/// The addresses the server listens on. Never every interface, unless that
/// was asked for by name: the server has no accounts, so the network
/// decides who reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenAddresses(Vec<SocketAddr>);

impl ListenAddresses {
    /// No address means the default one. `0.0.0.0` and `::` are refused
    /// unless `allow_all_interfaces`, however they are written
    /// (`::ffff:0.0.0.0` is `0.0.0.0`).
    pub fn new(
        addresses: Vec<SocketAddr>,
        allow_all_interfaces: bool,
    ) -> Result<Self, ValidationError> {
        let open = addresses
            .iter()
            .find(|address| address.ip().to_canonical().is_unspecified());
        match open {
            Some(address) if !allow_all_interfaces => Err(ValidationError(format!(
                "refusing to listen on every interface ({address}): listen on the machine's \
                 tailnet address instead (--listen <tailnet address>:{}), or pass \
                 --allow-all-interfaces",
                address.port()
            ))),
            _ if addresses.is_empty() => Ok(Self(vec![default_address()])),
            _ => Ok(Self(addresses)),
        }
    }

    pub fn as_slice(&self) -> &[SocketAddr] {
        &self.0
    }
}

fn default_address() -> SocketAddr {
    DEFAULT_ADDRESS.parse().expect("the default address parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_listen_on_this_machine_only_by_default() {
        let addresses = ListenAddresses::new(vec![], false);

        assert_eq!(
            addresses,
            Ok(ListenAddresses(vec![address("127.0.0.1:7777")]))
        );
    }

    #[test]
    fn it_should_listen_on_every_address_given() {
        let given = vec![address("127.0.0.1:7777"), address("100.64.0.1:7777")];

        let addresses = ListenAddresses::new(given.clone(), false);

        assert_eq!(addresses, Ok(ListenAddresses(given)));
    }

    #[test]
    fn it_should_fail_to_listen_on_every_interface() {
        let addresses = ListenAddresses::new(vec![address("0.0.0.0:7777")], false);

        assert_eq!(
            addresses,
            Err(ValidationError(
                "refusing to listen on every interface (0.0.0.0:7777): listen on the machine's \
                 tailnet address instead (--listen <tailnet address>:7777), or pass \
                 --allow-all-interfaces"
                    .to_string()
            ))
        );
    }

    #[test]
    fn it_should_fail_to_listen_on_every_ipv6_interface() {
        let addresses = ListenAddresses::new(vec![address("[::]:7777")], false);

        assert_eq!(
            addresses,
            Err(ValidationError(
                "refusing to listen on every interface ([::]:7777): listen on the machine's \
                 tailnet address instead (--listen <tailnet address>:7777), or pass \
                 --allow-all-interfaces"
                    .to_string()
            ))
        );
    }

    #[test]
    fn it_should_fail_to_listen_on_every_interface_written_as_ipv6() {
        let addresses = ListenAddresses::new(vec![address("[::ffff:0.0.0.0]:7777")], false);

        assert_eq!(
            addresses,
            Err(ValidationError(
                "refusing to listen on every interface ([::ffff:0.0.0.0]:7777): listen on the \
                 machine's tailnet address instead (--listen <tailnet address>:7777), or pass \
                 --allow-all-interfaces"
                    .to_string()
            ))
        );
    }

    #[test]
    fn it_should_listen_on_every_interface_if_allowed() {
        let given = vec![address("0.0.0.0:7777"), address("[::]:7777")];

        let addresses = ListenAddresses::new(given.clone(), true);

        assert_eq!(addresses, Ok(ListenAddresses(given)));
    }

    fn address(text: &str) -> SocketAddr {
        text.parse().unwrap()
    }
}
