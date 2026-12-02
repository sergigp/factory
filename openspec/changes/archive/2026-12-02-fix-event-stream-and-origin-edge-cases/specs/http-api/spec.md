## MODIFIED Requirements

### Requirement: Origin check
Requests to any path under `/api` (a path whose first non-empty, non-`.` segment is `api`), whether or not it matches a route, SHALL be let through when they carry no `Origin` and no `Sec-Fetch-Site: cross-site`, or an `Origin` that is allowed: `tauri://localhost`, `http://tauri.localhost`, `https://tauri.localhost`, `http://localhost:1420`, `http://127.0.0.1:1420`, an `allowed_origins` entry (trailing `/` ignored), or one whose host and port equal the request's `Host`, whatever the scheme. Others SHALL be refused before the route is looked at with `origin-not-allowed` (403).

#### Scenario: Desktop app
- **WHEN** a request to `/api/v1/version` carries `Origin: tauri://localhost`
- **THEN** it is 200

#### Scenario: Server's own page
- **WHEN** a request carries an `Origin` of `http://<the address it was sent to>`
- **THEN** it is served

#### Scenario: Configured origin
- **WHEN** `allowed_origins` is `["https://lab.example.ts.net/"]` and a request carries `Origin: https://lab.example.ts.net`
- **THEN** it is served

#### Scenario: Unknown origin
- **WHEN** a page of `https://elsewhere.example` posts a new task
- **THEN** the answer is 403 `origin-not-allowed` "a page of 'https://elsewhere.example' may not call this server: to let it, add the origin to `allowed_origins` under `[server]` in the factory's `server.toml`" and no task is added

#### Scenario: Cross-site request without Origin
- **WHEN** a request carries `Sec-Fetch-Site: cross-site` and no `Origin`
- **THEN** the answer is 403 `origin-not-allowed` "a page of another site may not call this server"

#### Scenario: Same-site browser request
- **WHEN** a request carries `Sec-Fetch-Site` `same-origin`, `same-site` or `none` and no `Origin`
- **THEN** it is served

#### Scenario: Unknown origin on a route the API does not have
- **WHEN** a page of `https://elsewhere.example` sends `GET /api/v1/bogus`, `GET /api/v2/version` or `GET //api/v1/version`
- **THEN** the answer is 403 `origin-not-allowed`, not 404 `not-found`

#### Scenario: Allowed origin on a route the API does not have
- **WHEN** a request to `/api/v1/bogus` carries `Origin: tauri://localhost`
- **THEN** the answer is 404 `not-found` "the API has no route /api/v1/bogus"

#### Scenario: Web UI is not checked
- **WHEN** a request for `/` carries `Origin: https://elsewhere.example`
- **THEN** the web UI's page is served
