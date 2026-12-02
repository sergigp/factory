## Why

`GET /api/v1/projects/{p}/tasks/{t}/events` answers 200 and then stays silent forever for a project or task that does not exist, where every other route about the task answers 404. And a page of a foreign origin asking for an `/api` path the API does not have gets 404 instead of 403, contrary to `docs/server.md` ("refused before the route is looked at").

## What Changes

- The task event stream refuses before streaming, as `GET …/tasks/{t}` does, when the project or the task is unknown: `project-not-found` (404), `not-found` (404) for the task, `invalid-input` (400) for a slug that is not one, `not-in-repository` (409) for a directory outside a repository. Whether the project is named or picked by directory.
- The origin check (and the cross-site check) covers every path under `/api`, also those that match no route (`/api/v1/bogus`, `/api/v2/…`, `//api/…`): a foreign `Origin` gets 403 `origin-not-allowed`, not 404. The web UI outside `/api` is unchanged.
- Out of scope: `GET` on an unknown task verb (`…/tasks/{t}/bogus`) stays 405.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `live-events`: the task event stream refuses an unknown project or task instead of streaming nothing.
- `http-api`: the origin check applies to every path under `/api`, not only to the routes the API has.

## Impact

- `crates/factory-server/src/http/events.rs` (task stream), `crates/factory-server/src/http/mod.rs` and `origins.rs` (where the origin guard is layered).
- CLI `run --follow`: an unknown task or project now fails on the events request instead of on the `run` request that follows it; same codes. Desktop app and browser use only `GET /events`: unaffected.
- No stored-file, CLI or JSON shape change.
