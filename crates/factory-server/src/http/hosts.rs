//! By which names the server may be reached. A web page of another site
//! can make the user's browser take the server for its own, by pointing a
//! name it owns at the server's address (DNS rebinding): its requests then
//! look like the server's own pages'. Such a request still says the name
//! it was sent to (`Host`), and that name is not one of the server's.

use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::HOST;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::error::HttpError;

const LOCALHOST: &str = "localhost";

/// The names the server answers to, beyond its addresses and `localhost`.
#[derive(Debug, Clone)]
pub struct AllowedHosts {
    names: Arc<Vec<String>>,
}

impl AllowedHosts {
    /// The names `configured` adds, as a client writes them without the
    /// port: `lab`, `lab.example.ts.net`.
    pub fn new(configured: &[String]) -> Self {
        let names = configured
            .iter()
            .map(|name| rooted(name.trim()).to_ascii_lowercase())
            .collect();
        Self {
            names: Arc::new(names),
        }
    }

    /// Whether the server may be reached as `host`, a `Host` header: an
    /// address (a name is what rebinding needs), `localhost`, or a name
    /// that was allowed.
    fn allows(&self, host: &str) -> bool {
        let name = name_of(host).to_ascii_lowercase();
        let name = rooted(&name);
        is_address(name) || name == LOCALHOST || self.names.iter().any(|allowed| allowed == name)
    }
}

/// Refuses, before anything is done, a request sent to a name the server
/// does not answer to. A request that names no host is let through: every
/// browser names one.
pub async fn guard(State(allowed): State<AllowedHosts>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(HOST)
        .map(|host| String::from_utf8_lossy(host.as_bytes()).into_owned());
    match host {
        Some(host) if !allowed.allows(&host) => {
            HttpError::host_not_allowed(name_of(&host)).into_response()
        }
        _ => next.run(request).await,
    }
}

/// The name in a `Host` header, without its port. An IPv6 address keeps
/// its brackets.
fn name_of(host: &str) -> &str {
    match host.rfind(':') {
        Some(colon) if !host[colon..].contains(']') => &host[..colon],
        _ => host,
    }
}

/// A name without the one dot that may end it (`lab.example.ts.net.`).
fn rooted(name: &str) -> &str {
    name.strip_suffix('.').unwrap_or(name)
}

/// An IPv4 address, or an IPv6 one between its brackets.
fn is_address(name: &str) -> bool {
    let bracketed = name
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'));
    match bracketed {
        Some(inside) => inside.parse::<Ipv6Addr>().is_ok(),
        None => name.parse::<Ipv4Addr>().is_ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_answer_to_its_addresses_and_to_localhost() {
        let hosts = AllowedHosts::new(&[]);

        let allowed: Vec<bool> = [
            "127.0.0.1:7777",
            "100.64.0.1",
            "[::1]:7777",
            "[fd7a::1]",
            "localhost:7777",
            "LOCALHOST",
        ]
        .iter()
        .map(|host| hosts.allows(host))
        .collect();

        assert_eq!(allowed, vec![true; 6]);
    }

    #[test]
    fn it_should_answer_to_the_names_it_was_given() {
        let hosts = AllowedHosts::new(&["Lab.example.ts.net.".to_string(), " lab ".to_string()]);

        let allowed: Vec<bool> = ["lab:7777", "lab.example.ts.net", "LAB.example.ts.net.:443"]
            .iter()
            .map(|host| hosts.allows(host))
            .collect();

        assert_eq!(allowed, vec![true; 3]);
    }

    #[test]
    fn it_should_not_answer_to_any_other_name() {
        let hosts = AllowedHosts::new(&["lab".to_string()]);

        let allowed: Vec<bool> = [
            "elsewhere.example:7777",
            "lab.elsewhere.example",
            "127.0.0.1.elsewhere.example",
            "localhost.elsewhere.example",
            "[elsewhere.example]:7777",
            "[lab]",
            "lab..",
            "localhost..:7777",
            "",
        ]
        .iter()
        .map(|host| hosts.allows(host))
        .collect();

        assert_eq!(allowed, vec![false; 9]);
    }
}
