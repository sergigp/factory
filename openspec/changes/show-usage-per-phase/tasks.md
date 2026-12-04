# Tasks

## 1. Walking skeleton

- [ ] 1.1 Create every type and signature of design.md's ## Types & Signatures and wire them end to end: `SessionUsage` (`from_log_tail` returns None), `SessionStart.usage` and `with_usage`, `TimelineEntry::Session.usage`, `text_files::tail` (reads the whole file), `TimelineFinder::sessions` calling `tail` and `from_log_tail`, `SessionUsageView` with the `micro_dollars` serde module and `TimelineEntryView::Session.usage`; TS `SessionUsage`, `AgentSession.usage` and the `session` timeline entry's `usage`, `sessionOf` copying it, the fake factory's sessions with `usage: null`, `task/usage.ts` (`phaseUsage` returns `[]`), `UsageSection` rendering nothing, placed in `TaskAside` above "History". Done when the workspace builds and `scripts/run-tests.sh --lint --rust --web` pass.

## 2. Behaviour (TDD)

- [ ] 2.1 `api/tests.rs`: `it_should_give_a_session_the_usage_its_log_ends_with`: a log ending in `{"type":"result","total_cost_usd":1.04,"usage":{"output_tokens":9982,"cache_creation_input_tokens":59690}}` → `usage` `{ cost_usd: 1_040_000 micros, output_tokens: 9982, cache_write_tokens: 59690 }`.
- [ ] 2.2 `api/tests.rs`: `it_should_give_a_session_no_usage_while_its_log_has_no_result`: a log of `assistant` lines only → `usage` None.
- [ ] 2.3 `api/tests.rs`: `it_should_give_a_session_no_usage_when_its_result_line_is_cut_short`: a log ending in `{"type":"result","total_cost_usd":1.` → None.
- [ ] 2.4 `api/tests.rs`: `it_should_give_a_session_no_usage_when_its_result_lacks_a_field`: a `result` line without `usage.cache_creation_input_tokens` → None.
- [ ] 2.5 `api/tests.rs`: `it_should_read_the_usage_of_the_last_result_line`: two `result` lines → the second one's usage.
- [ ] 2.6 `api/tests.rs`: `it_should_print_a_session_line_the_same_with_usage`: the text form of a session with usage equals the one without.
- [ ] 2.7 `factory-server` `http/tests.rs`: `it_should_answer_the_timeline_with_the_usage_of_each_session`: `usage` is `{"cost_usd": 1.04, "output_tokens": 9982, "cache_write_tokens": 59690}`, and `null` for a log without a result line.
- [ ] 2.8 `http-factory.test.ts`: `it("should read the usage of each session from the timeline")`: usage copied; a session entry with no `usage` key reads as null.
- [ ] 2.9 `TaskAside.test.tsx`: `it("should show the usage of each phase above the history, with a total")`: planning 300 s $1.50 and 420 s $2.73, building 3900 s $7.40 → "Planning · 12 min · $4.23", "Building · 1 h 05 min · $7.40", "Total · 1 h 17 min · $11.63", the section before "History".
- [ ] 2.10 `TaskAside.test.tsx`: `it("should say the tokens of a phase in thousands and millions")`: "60.3k output · 224.8k cache write" and "512 output · 1.3M cache write".
- [ ] 2.11 `TaskAside.test.tsx`: `it("should mark the cost of a phase with a run without a cost yet")`: a killed building session without usage → "$7.40+" with title "1 run without a cost yet", the Total cost ends in "+".
- [ ] 2.12 `TaskAside.test.tsx`: `it("should count an agent at work as a run without a cost yet")`: a verification session at work → "$0.00+".
- [ ] 2.13 `TaskAside.test.tsx`: `it("should leave a session without a duration out of the run time")`: sessions of 300 s and null in planning → "5 min".
- [ ] 2.14 `TaskAside.test.tsx`: `it("should hide the usage of a task without sessions")`: no "Usage" heading.

## 3. Infrastructure adapters (TDD)

- [ ] 3.1 `text_files`: `it_should_read_a_short_file_whole_as_its_tail`.
- [ ] 3.2 `text_files`: `it_should_read_only_the_last_bytes_of_a_long_file`: a 300 KiB file with a marker in its first line → the tail of 256 KiB has no marker and ends with the file's last line.
- [ ] 3.3 `text_files`: `it_should_fail_to_read_the_tail_of_a_missing_file`.

## 4. Verification

- [ ] 4.1 Run `scripts/run-tests.sh --lint --rust --web --web-ui`; all pass.
- [ ] 4.2 Manual (agent): with FACTORY_HOME in a temporary directory, set up a factory as `e2e-tests/helpers/factory.js` does, start `factory serve --listen 127.0.0.1:<free port>` from a build with the `web-ui` feature and add a task. Write two session logs into its `logs/agents/`: `<stamp>-planning.jsonl` ending in a `result` line, and `<stamp>-building.jsonl` without one. `curl` the task's timeline: the planning session has the `usage` written, the building one `null`. In the Playwright MCP browser open the task: "Usage" sits above "History", the Planning row shows its cost and tokens, the Building row's cost reads "$0.00+"; screenshot it. Stop the server and delete the temporary FACTORY_HOME.
- [ ] 4.3 Manual (human): open a task with real agent runs in the Tauri window and check that the Usage rows and the total read right next to the History.
