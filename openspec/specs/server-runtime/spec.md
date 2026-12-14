# server-runtime Specification

## Purpose
The factory server as a process: `factory serve`, the addresses it listens on and refuses, its configuration file `server.toml`, how it stops, the web UI it serves outside `/api` (the `web-ui` build feature), and the systemd user unit and update script that run it on the lab.
The API itself is `http-api`; agent scheduling is `scheduler`; the CLI's client side is `cli`.

## Requirements

### Requirement: Serve command
`factory serve` SHALL start the server on this machine and run until it fails or is told to stop. It SHALL take `--listen <ip:port>`, repeatable, defaulting to `127.0.0.1:7777`, and `--allow-all-interfaces`. Before it serves, it SHALL create the factory home (`~/.factory`, or `$FACTORY_HOME`) if it is missing, failing with "could not create <home>" if it cannot; it SHALL NOT create the playbooks directory. Once bound it SHALL print `factory server listening on http://<address>` on standard output for each address. Port 0 SHALL take a free port. An address that cannot be bound SHALL fail with "could not listen on <address>".

#### Scenario: Default address
- **WHEN** `factory serve` is run with no flags
- **THEN** it listens on `127.0.0.1:7777` and prints `factory server listening on http://127.0.0.1:7777`

#### Scenario: Several addresses
- **WHEN** `factory serve --listen 127.0.0.1:7777 --listen 100.64.0.1:7777` is run
- **THEN** it listens on both and prints a line for each

#### Scenario: Fresh machine
- **WHEN** `factory serve` is run and the factory home does not exist
- **THEN** the factory home exists, and `<factory home>/playbooks` does not

### Requirement: Refusal to listen on every interface
`factory serve` SHALL refuse with `invalid-input`, before binding anything, any listen address whose IP is unspecified (`0.0.0.0`, `::`, or `::ffff:0.0.0.0`) unless `--allow-all-interfaces` is given.

#### Scenario: Every IPv4 interface
- **WHEN** `factory serve --listen 0.0.0.0:7777` is run
- **THEN** it fails with "refusing to listen on every interface (0.0.0.0:7777): listen on the machine's tailnet address instead (--listen <tailnet address>:7777), or pass --allow-all-interfaces"

#### Scenario: Every IPv6 interface, however written
- **WHEN** `factory serve --listen [::]:7777` or `--listen [::ffff:0.0.0.0]:7777` is run
- **THEN** it is refused the same way, naming the address as given

#### Scenario: Allowed explicitly
- **WHEN** `factory serve --listen 0.0.0.0:7777 --listen [::]:7777 --allow-all-interfaces` is run
- **THEN** it listens on both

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

### Requirement: max_agents must allow an agent
`serve` SHALL refuse to start when `server.toml` sets `max_agents = 0`.

#### Scenario: Zero agents
- **WHEN** `server.toml` has `[server]` `max_agents = 0`
- **THEN** `serve` fails with "`max_agents` is 0 in <path>: the server would never start an agent; give it at least 1, and pause the scheduler (`factory scheduler pause`) to start none"

### Requirement: Server address given to agents
The server SHALL set `FACTORY_SERVER` for every agent it starts to `http://<address>` of itself as reachable from its own machine: the first address it listens on, in listen order, that is a loopback address, taken as is, or an unspecified address, taken as the loopback address of the same family with that port; else the first address it listens on.

#### Scenario: Tailnet and loopback
- **WHEN** the server listens on `100.64.0.1:7777` and `127.0.0.1:7778`
- **THEN** agents get `FACTORY_SERVER=http://127.0.0.1:7778`

#### Scenario: Every interface
- **WHEN** the server listens on `0.0.0.0:7777`, or on `[::]:7777`
- **THEN** agents get `http://127.0.0.1:7777`, or `http://[::1]:7777`

#### Scenario: Every interface listed before loopback
- **WHEN** the server listens on `0.0.0.0:7777` and `127.0.0.1:7778`, in that order
- **THEN** agents get `FACTORY_SERVER=http://127.0.0.1:7777`

#### Scenario: No loopback
- **WHEN** the server listens on `100.64.0.1:7777` and `192.168.1.2:7778`
- **THEN** agents get `FACTORY_SERVER=http://100.64.0.1:7777`

### Requirement: Stopping the server
The `serve` process SHALL take over SIGTERM, SIGINT, SIGHUP and SIGQUIT from before any agent can start, and stop on the first one, even one received while starting. However the server ends (signal, listener failure, panic), it SHALL first stop the scheduler and its agents (see `scheduler`), giving runs about 20 seconds in total, and name on standard error the tasks it left behind.

#### Scenario: SIGTERM with an agent at work
- **WHEN** the server receives SIGTERM while an agent is at work on a task
- **THEN** the agent is stopped, the process exits, and the task stays in its phase
- **AND** when the server is started again the scheduler starts a fresh agent for it

### Requirement: Web UI routing
`GET` and `HEAD` requests to paths outside `/api` SHALL be answered by the web UI; any other method there SHALL be refused with `not-found` "the API has no route <path>" (404). The host check (see `http-api`) SHALL apply to these requests; the origin check SHALL NOT.

#### Scenario: Write outside the API
- **WHEN** a client sends `POST /tasks`
- **THEN** the answer is 404 with `{"error": "the API has no route /tasks", "code": "not-found"}`

#### Scenario: Page from an unknown name
- **WHEN** a browser asks for `/` with `Host: elsewhere.example`
- **THEN** the answer is 403 `host-not-allowed`

### Requirement: Web UI with the web-ui feature
A server built with the `web-ui` feature SHALL embed the front end's build (`apps/desktop/dist`) and answer a path naming a file of it with that file, a path that looks like a file (under `/assets/`, or a last segment containing `.`) but is not in the build with 404 `not-found` "the API has no route <path>", and any other path, `/` included, with the front end's `index.html`.

#### Scenario: Screen path
- **WHEN** a browser asks for `/` or `/tasks/add-due-dates`
- **THEN** both are 200 with `index.html`, `Content-Type: text/html; charset=utf-8` and `Cache-Control: no-cache`

#### Scenario: HEAD on the page
- **WHEN** a client sends `HEAD /`
- **THEN** the answer is 200 with `content-type: text/html; charset=utf-8` and an empty body

#### Scenario: Built asset
- **WHEN** a browser asks for the script `index.html` names under `/assets/`
- **THEN** it is 200 with `text/javascript; charset=utf-8` and `Cache-Control: public, max-age=31536000, immutable`

#### Scenario: Content types
- **WHEN** a built file is served
- **THEN** its `Content-Type` follows its extension: `html` text/html, `js`/`mjs` text/javascript, `css` text/css (each `; charset=utf-8`), `svg` image/svg+xml, `json`/`map` application/json, `webmanifest` application/manifest+json, `png`, `jpg`/`jpeg`, `gif`, `webp`, `avif` images, `ico` image/x-icon, `woff`/`woff2`/`ttf` fonts, `wasm` application/wasm, `txt` text/plain; charset=utf-8, anything else application/octet-stream
- **AND** files outside `assets/` are served with `Cache-Control: no-cache`

#### Scenario: Missing file
- **WHEN** a browser asks for `/favicon.ico`, `/robots.txt`, `/tasks/gone.js` or `/assets/gone.js` and the build has no such file
- **THEN** each is 404 with `{"error": "the API has no route <path>", "code": "not-found"}`

### Requirement: Web UI without the web-ui feature
A server built without the `web-ui` feature (the default) SHALL answer `/` with a plain-text page saying how to build one with it, and every other path outside `/api` with 404 `not-found` "the API has no route <path>".

#### Scenario: Root without the web UI
- **WHEN** a browser asks for `/`
- **THEN** it gets 200, `text/plain; charset=utf-8`, `Cache-Control: no-cache`, and the text "This factory server was built without the web UI. Its API is at /api/v1." followed by the commands `(cd apps/desktop && npm ci && npm run build)` and `cargo build --release --locked -p factory-cli --features web-ui`

#### Scenario: Screen path without the web UI
- **WHEN** a browser asks for `/tasks/add-due-dates`
- **THEN** the answer is 404 "the API has no route /tasks/add-due-dates"

### Requirement: Systemd user unit
The repository SHALL ship `deploy/factory.service`, a systemd user unit running `factory serve --listen 127.0.0.1:7777 --listen <first tailnet IPv4 address>:7777` once `tailscale ip -4` answers (waiting at most 60 seconds, failing the start otherwise), restarting on failure after 5 seconds, sending SIGTERM to the server alone on stop (`KillMode=mixed`) and killing what is left after 30 seconds, and wanted by `default.target`.

#### Scenario: Service start on the lab
- **WHEN** the unit is started and Tailscale has an IPv4 address
- **THEN** the server listens on `127.0.0.1:7777` and on that tailnet address, port 7777

#### Scenario: Tailnet address never appears
- **WHEN** `tailscale ip -4` does not answer within 60 seconds
- **THEN** the start fails and systemd tries again after 5 seconds

#### Scenario: Service environment
- **WHEN** the unit starts the server
- **THEN** it reads optional `VAR=value` lines from `~/.config/factory/factory.env`, and sets `PATH=~/.cargo/bin:~/.local/bin:/usr/local/bin:/usr/bin:/bin` and `DISABLE_AUTOUPDATER=1`

### Requirement: Update script
`scripts/update-factory.sh` SHALL build the web UI and the release binary with the `web-ui` feature before touching the running service, so a failed build leaves it as it is; then stop the service if active, install the binary as `~/.cargo/bin/factory` and the unit file if it differs, reload systemd, enable and start the service, and wait for it to answer.

#### Scenario: Failed build
- **WHEN** the web UI (`npm ci`, `npm run build` in `apps/desktop`) or the binary fails to build
- **THEN** the script exits with failure and the running service is not stopped

#### Scenario: Successful update
- **WHEN** both builds succeed
- **THEN** the unit file is installed to `$XDG_CONFIG_HOME/systemd/user` (default `~/.config/systemd/user`) only if it changed, the service is restarted with the new binary, and the script prints `factory scheduler status` and exits 0 once it succeeds

#### Scenario: Server does not answer
- **WHEN** `factory scheduler status` does not succeed within 90 attempts one second apart
- **THEN** the script prints "factory: the server does not answer; see journalctl --user -u factory.service" on standard error and exits 1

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

### Requirement: Heavy-work slots
`server.toml`'s `[server]` table SHALL accept `heavy_slots`: how many gates and `factory heavy` runs may run their commands at once on the machine, across every project (see `phase-gates` and `cli`). It SHALL default to 1 when the file or the key is missing. Every factory process that takes a slot (the server, and the CLI when it runs a gate in-process or runs `factory heavy`) SHALL read it from the `server.toml` of the factory's home. `serve` SHALL refuse to start when it is 0, with a message saying no gate would ever run and to give it at least 1.

#### Scenario: Default
- **WHEN** `server.toml` has no `heavy_slots`
- **THEN** one gate or `factory heavy` run at a time runs its commands on the machine

#### Scenario: Configured
- **WHEN** `server.toml` has `[server]` `heavy_slots = 2`
- **THEN** two may run their commands at once, and a third waits

#### Scenario: Zero slots
- **WHEN** `server.toml` has `[server]` `heavy_slots = 0`
- **THEN** `serve` fails, naming `heavy_slots` and the file
