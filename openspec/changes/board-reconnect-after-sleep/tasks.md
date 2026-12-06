# Tasks

## Walking skeleton

- [ ] Create every type and signature of design.md's `## Types & Signatures` in the files it names: `KEEP_ALIVE_EVERY` and `keep_alive()` in `events.rs` returning `KeepAlive::default()` for now; the `tokio` dev-dependency with `test-util`; `EventStream.addEventListener`, `Wakes`, `SILENT_FOR_MS`, the `wakes` parameter of `createServerEvents` (default `browserWakes`, registering nothing yet and returning a no-op stop) in `server-events.ts`; `READ_DEADLINE_MS` and `withinDeadline` (calling `read` with a never-aborted signal) in `http-factory.ts`. Give `fakeBrowser`'s streams in `server-events.test.ts` and every other fake `EventStream` (`http-factory.test.ts`, test-support) an `addEventListener` that records the keep-alive listener and a `keepAlive()` to fire it; add a fake `Wakes` with `wake()` and a count of handlers. Make the server test helpers `heard` and `next_data` in `crates/factory-server/src/http/tests.rs` skip `data: keep-alive` lines. Done when `cargo build` and `scripts/run-tests.sh --rust --web` pass with no new tests.

## Behaviour

- [ ] `it_should_send_a_keep_alive_after_15_seconds_of_silence` (`crates/factory-server/src/http/tests.rs`): the event streams send `event: keep-alive` / `data: keep-alive` after 15 s of silence.
- [ ] `it("should open a new stream if the stream hears nothing for 30 seconds")` (`server-events.test.ts`): the silence watchdog replaces a stream that heard nothing for `SILENT_FOR_MS`.
- [ ] `it("should keep a stream that hears keep-alives")`: a `keep-alive` message rearms the watchdog.
- [ ] `it("should keep a stream that hears events")`: an event rearms the watchdog.
- [ ] `it("should open a new stream when the machine wakes")`: a wake replaces the stream, and its connection tells the listeners.
- [ ] `it("should open a stream waiting to be opened again only once on a wake")`: a wake clears the pending 5 s retry.
- [ ] `it("should stop listening for wakes when nobody listens")`: wakes are heard only while something listens.
- [ ] `it("should hear wakes when the page becomes visible or goes online")`: `browserWakes` listens to `visibilitychange` (visible) and `online`.
- [ ] `it("should fail a read the server does not answer in 20 seconds")` (`http-factory.test.ts`): GET requests abort after `READ_DEADLINE_MS` with "the factory server at <address> did not answer in 20 seconds".
- [ ] `it("should send the next read after one timed out")`: a timed-out read leaves later reads free to run.
- [ ] `it("should wait for a write however long it takes")`: writes are sent with no deadline.

## End to end

- [ ] `test('the board catches up when the network comes back')` in `e2e-tests/tests/live-updates.spec.js`: offline, another client adds a task, back online; the card appears without a reload.

## Verification

- [ ] Run `cargo build`, `scripts/run-tests.sh --rust --web-ui --web --e2e` and `scripts/run-tests.sh --lint`; all pass.
- [ ] Manual (agent): with `FACTORY_HOME` in a temporary directory, start `factory serve --listen 127.0.0.1:<free port>`; `curl -N http://127.0.0.1:<port>/api/v1/events` for 20 s shows `event: keep-alive` then `data: keep-alive` after about 15 s; then stop the server and delete the temporary `FACTORY_HOME`.
- [ ] Manual (agent): against the same kind of server, open the board with the Playwright MCP browser, dispatch `visibilitychange` (with `document.visibilityState` set to `visible`) from the page; the network panel shows a new `GET /api/v1/events` and a new `GET /api/v1/tasks`; then stop the server and delete the temporary `FACTORY_HOME`.
