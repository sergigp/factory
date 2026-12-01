//! `factory serve`: the core's API over HTTP, under `/api/v1`, the stream
//! of what changed, and the scheduler that starts the agents. The server is
//! the one process that changes the factory's state; every front end is its
//! client.

pub mod events;
pub mod factory;
pub mod http;
pub mod listen_addresses;
pub mod scheduler;
pub mod server;
pub mod server_config;
#[cfg(test)]
mod test_support;

/// The version of the HTTP API. A client refuses a server with another one.
pub const API_VERSION: u32 = 1;

/// Where every route lives, so the web UI can have `/`.
pub const API_ROOT: &str = "/api/v1";

/// The variable that names the factory server to its clients. The server
/// sets it for the agents it starts, to its own address on this machine.
pub const SERVER_VARIABLE: &str = "FACTORY_SERVER";

/// What stands in a route for a project's name or a task's slug that is
/// given in the query instead (`?project=`, `?task=`), or for the project
/// when none is named: it is then the one of the caller's `directory`.
pub const ELSEWHERE: &str = "-";
