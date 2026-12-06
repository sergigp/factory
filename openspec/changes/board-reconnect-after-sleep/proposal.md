# Proposal

## Why

After the Mac sleeps and wakes, the board stays frozen until the app is reloaded: the server dropped the event stream during sleep, the Mac's end still looks open, nothing notices, and one read hung on the dead connection holds back every later read of its view.

## What Changes

- The server's event streams (`/api/v1/events`, `…/tasks/{t}/events`) send a named `keep-alive` message every 15 s of silence instead of an SSE comment, so a browser client can see it.
- The app treats an event stream that hears nothing (no event, no keep-alive, no open) for 30 s as dead: it closes it and opens a new one, which reads the board again.
- The app opens a new event stream (and so reads again) when the page becomes visible and when the browser goes back online.
- The app's reads (GET requests) give up after 20 s with "the factory server at <address> did not answer in 20 seconds", so a hung read no longer blocks the next one. Writes keep no deadline.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-events`: keep-alives become a named `keep-alive` message, sent after 15 s without an event, on both event streams.
- `desktop-shell`: the event stream is replaced when silent for 30 s, on page visible and on back online; reads time out after 20 s with their own message.

## Impact

- `crates/factory-server/src/http/events.rs`: the keep-alive of both event streams.
- `apps/desktop/src/api/server-events.ts`: silence watchdog, wake handling.
- `apps/desktop/src/api/http-factory.ts`: deadline on reads.
- Clients: the CLI keeps only JSON data lines and the log stream is untouched, so neither changes. Older apps ignore the named message.
- No new dependency (`tokio`'s `test-util` feature as a dev-dependency only).

## Evidence

- The server's `/api/v1/events` stream, read with `curl -N` against a local `factory serve`, showing `event: keep-alive` / `data: keep-alive` after 15 s of silence.
- The Vitest and e2e runs of the new tests passing.

## Manual checks for the reviewer

- In the desktop app (Tauri window) on the Mac, with no agent building: sleep the Mac for a few minutes, wake it, run `factory question add` on a task; the board shows the change within about 30 seconds without a reload.
