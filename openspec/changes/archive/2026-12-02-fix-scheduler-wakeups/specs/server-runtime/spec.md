## MODIFIED Requirements

### Requirement: Server configuration file
The server SHALL read `server.toml` in the factory's home (`FACTORY_HOME`, default `~/.factory`) once when it starts, from its `[server]` table: `max_agents` (default 3), `pass_interval_secs` (seconds between the scheduler's timed passes, see `scheduler`; default 10), `allowed_origins` (`scheme://host[:port]` entries, default none) and `allowed_hosts` (names without port, default none). A missing file, empty file or missing key SHALL mean the defaults. A file that cannot be read or parsed SHALL make `serve` fail with "could not read <path>".

#### Scenario: No file
- **WHEN** there is no `server.toml`
- **THEN** the server runs at most 3 agents from the queue at once, makes a timed pass every 10 seconds, and allows only the built-in origins and hosts

#### Scenario: Configured values
- **WHEN** `server.toml` has `[server]` with `max_agents = 5`, `pass_interval_secs = 30`, `allowed_origins = ["https://lab.example.ts.net"]` and `allowed_hosts = ["lab.example.ts.net"]`
- **THEN** the server runs 5 agents at once, makes a timed pass every 30 seconds, and allows that origin and that host name

#### Scenario: Unparseable value
- **WHEN** `server.toml` has `max_agents = "many"`
- **THEN** `serve` fails with "could not read <path to server.toml>"

## ADDED Requirements

### Requirement: pass_interval_secs must be between 1 and 3600
`serve` SHALL refuse to start when `server.toml` sets `pass_interval_secs` to 0 or to more than 3600.

#### Scenario: Zero interval
- **WHEN** `server.toml` has `[server]` `pass_interval_secs = 0`
- **THEN** `serve` fails with "`pass_interval_secs` is 0 in <path>: the scheduler would pass over the queue without pause; give it at least 1"

#### Scenario: Interval over an hour
- **WHEN** `server.toml` has `[server]` `pass_interval_secs = 3601`
- **THEN** `serve` fails with "`pass_interval_secs` is 3601 in <path>: a task freed outside the server would wait that long to start; give it at most 3600"

#### Scenario: Interval of an hour
- **WHEN** `server.toml` has `[server]` `pass_interval_secs = 3600`
- **THEN** the server starts and makes a timed pass every 3600 seconds
