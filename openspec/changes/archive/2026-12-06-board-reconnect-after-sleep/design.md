# Design

## Review

- Keep-alive as a named SSE message `keep-alive` (data `keep-alive`), not an unnamed message with a heartbeat `kind`: `onmessage` listeners, the CLI and older apps never see it.
- Silence watchdog in the app (30 s, two keep-alives missed), not a server-side close: the server cannot tell a sleeping Mac from a quiet one.
- Wake = `visibilitychange` to visible and `online`, injected into `createServerEvents` as a `Wakes` source (like `open`), not a React hook: the one shared stream owns its lifecycle.
- A wake or a silent stream always replaces the stream; the reload comes from the existing `onConnect`, no new reload path.
- Read deadline 20 s on GET requests only (body included), with an `AbortController` + `setTimeout`, not `AbortSignal.timeout` (fake timers cannot drive it); writes keep no deadline, as a retried write could act twice.
- Changed types: `EventStream` (gains `addEventListener("keep-alive")`), new `Wakes`; `createServerEvents` gains a `wakes` parameter. No port changes.
- Public API: both event streams send `event: keep-alive` / `data: keep-alive` after 15 s of silence instead of a comment. Storage: none.
- Out of scope: the log stream's liveness, timeouts on writes, notifications missed while asleep.
- Assumed: 15 s keep-alive / 30 s silence / 20 s read deadline; `tokio` `test-util` added as a dev-dependency feature only; the server test helpers learn to skip `keep-alive` data lines.
- Risk: whether WKWebView fires `visibilitychange` on wake is unverified; the watchdog catches it within 30 s either way.
- Check: the test names in ## Test Plan are the behaviour contract; review those and the verification report, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: A silent stream (or a wake) is replaced and the board read again
---
sequenceDiagram
    participant W as watchdog / wakes
    participant SE as createServerEvents
    participant ES as EventSource
    participant HF as http-factory onChange
    participant UF as useFactory load (coalesced)
    W->>SE: replace()
    SE->>ES: close() old stream
    SE->>ES: open(address + "/api/v1/events")
    ES-->>SE: onopen
    SE->>HF: listener.onConnect()
    HF->>UF: load()
    UF->>HF: factory.board()
    alt server answers within 20 s
        HF-->>UF: ProjectBoard[]
    else no answer in 20 s
        HF-->>UF: Error "did not answer in 20 seconds"
        UF->>HF: next load runs
    end
```

## Types & Signatures

```rust
// crates/factory-server/src/http/events.rs
/// How long a stream stays silent before it says it is alive.
const KEEP_ALIVE_EVERY: Duration = Duration::from_secs(15);

/// A message named `keep-alive`, data `keep-alive`, after `KEEP_ALIVE_EVERY` of silence.
fn keep_alive() -> KeepAlive;
```

```toml
# crates/factory-server/Cargo.toml
[dev-dependencies]
tokio = { version = "1", features = ["test-util", "macros", "rt"] }
```

```ts
// apps/desktop/src/api/server-events.ts
/** The part of the browser's `EventSource` the app uses. */
export interface EventStream {
  onmessage: ((message: { data: string }) => void) | null;
  onopen: (() => void) | null;
  onerror: (() => void) | null;
  readonly readyState: number;
  addEventListener(type: "keep-alive", listener: () => void): void;
  close(): void;
}

/** Calls `onWake` each time the machine may have slept or lost the
 * network. Returns how to stop. */
export type Wakes = (onWake: () => void) => () => void;

/** How long a stream may hear nothing before it is taken for dead. */
export const SILENT_FOR_MS = 30_000;

export function createServerEvents(
  address: string,
  open?: (url: string) => EventStream,
  wakes?: Wakes, // default: browserWakes
): ServerEvents;

/** `visibilitychange` to visible on `document`, `online` on `window`. */
function browserWakes(onWake: () => void): () => void;
```

```ts
// apps/desktop/src/api/http-factory.ts
/** How long a read may take, its body included. */
export const READ_DEADLINE_MS = 20_000;

/** Runs `read` with a signal aborted after `READ_DEADLINE_MS`; whatever
 * it fails with once aborted becomes "the factory server at <address>
 * did not answer in 20 seconds". */
async function withinDeadline<T>(address: string, read: (signal: AbortSignal) => Promise<T>): Promise<T>;
```

## Call Stack

Keep-alive (server):
- `events::stream` / `events::stream_of_task` → `sent_from(listening, wanted)` → `Sse::new(..).keep_alive(keep_alive())` → `KeepAlive::new().interval(KEEP_ALIVE_EVERY).event(SseEvent::default().event("keep-alive").data("keep-alive"))`.

Silent stream (app):
- `connect()` → `open(url)` → `listen(stream)`: `onopen`, `onmessage`, `addEventListener("keep-alive")` each call `heard()` → `clearTimeout(watchdog)`, `watchdog = setTimeout(replace, SILENT_FOR_MS)`.
- `replace()` → `clearTimeout(retry)`, `clearTimeout(watchdog)`, `stream.close()` → `connect()` → `onopen` → each `listener.onConnect()` → `http-factory` `onChange` → `useFactory`'s `load()`.
- `disconnect()` (last listener gone) also clears the watchdog and calls the stop returned by `wakes`.

Wake (app):
- first `subscribe` → `connect()` and `stopWakes = wakes(replace)`.
- `browserWakes`: `document` `visibilitychange` with `visibilityState === "visible"` → `onWake()`; `window` `online` → `onWake()` → `replace()`.

Read with a deadline (app):
- `get(route)` and `attachment(..)` → `withinDeadline(address, (signal) => ask("GET", route, undefined, signal))` → `AbortController`, `setTimeout(abort, READ_DEADLINE_MS)` → `reachWith(.., { ..init, signal })` → `send(url, init)` → `response.json()` → `clearTimeout` in `finally`; on failure with `signal.aborted` → throw `Error("the factory server at <address> did not answer in 20 seconds")`.
- `act` / `add` / `remove` / `attach` (writes) → `ask` / `reachWith` with no signal.

## Test Plan

1. Through the entry point
   - Rust, `crates/factory-server/src/http/tests.rs` (handler called directly, `#[tokio::test(start_paused = true)]`):
     - `it_should_send_a_keep_alive_after_15_seconds_of_silence`: the first frame of `events::stream`'s body, read with time paused, is `event: keep-alive\ndata: keep-alive\n\n`, and it does not arrive before 15 s.
   - `apps/desktop/src/api/server-events.test.ts` (fake `open`, fake `Wakes`, fake timers):
     - `it("should open a new stream if the stream hears nothing for 30 seconds")`: at 29 999 ms one stream; at 30 000 ms the first is closed and a second opened; its `onopen` calls `onConnect`.
     - `it("should keep a stream that hears keep-alives")`: a keep-alive every 15 s for 90 s leaves one stream.
     - `it("should keep a stream that hears events")`: an event every 20 s for 90 s leaves one stream.
     - `it("should open a new stream when the machine wakes")`: a wake closes the stream and opens a second; its `onopen` calls `onConnect`.
     - `it("should open a stream waiting to be opened again only once on a wake")`: after `fail(CLOSED)` a wake opens a second stream at once, and 5 s later there are still two.
     - `it("should stop listening for wakes when nobody listens")`: after the last listener stops, the fake `Wakes` has no handler and a wake opens nothing.
     - `it("should hear wakes when the page becomes visible or goes online")`: default wakes; dispatching `visibilitychange` (visible) on `document`, then `online` on `window`, opens a second then a third stream.
   - `apps/desktop/src/api/http-factory.test.ts` (stub server that can hang until aborted, fake timers):
     - `it("should fail a read the server does not answer in 20 seconds")`: `board()` rejects with "the factory server at http://lab:7777 did not answer in 20 seconds" after 20 000 ms, not before.
     - `it("should send the next read after one timed out")`: after the first `board()` times out, a second `board()` is sent and resolves with the board.
     - `it("should wait for a write however long it takes")`: `plan()` answered after 60 s resolves; its request carries no signal.
4. End to end
   - `e2e-tests/tests/live-updates.spec.js`: `test('the board catches up when the network comes back')`: with the board open, `context.setOffline(true)`, another client adds a task, `context.setOffline(false)`; the task's card appears without a reload.
