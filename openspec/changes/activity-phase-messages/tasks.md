## 1. Walking skeleton

- [x] 1.1 Add `HistoryDetails`, `StallExit`, `WaitingOn` (`domain/task/history_details.rs`), `HistoryEntry.details`, the new `Task::stall`/`Task::report` parameters, `OutcomeReporter::new(tasks, questions, findings, clock)` (update wiring, CLI and test support), `TimelineEntryView::History.details`, the TS `HistoryDetails` type and timeline field, and `ActivityWhat` text `phase` (not rendered yet). Bodies record no details yet (`None`, `WaitingOn::Other`, `StallExit::Ended`). Workspace builds; existing tests pass (update their literals for the new field/params only).

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_record_how_a_stalled_agent_exited`: a stall from an agent that exited 1 records `AgentStalled{Failed}`
- [x] 2.2 `it_should_record_a_timed_out_stall`: a timed-out stall records `AgentStalled{TimedOut}`
- [x] 2.3 `it_should_record_that_a_needs_human_report_waits_on_questions`: open question → `Waiting{Questions}`
- [x] 2.4 `it_should_record_that_a_needs_human_report_waits_on_findings`: finding awaiting a decision → `Waiting{Findings}`
- [x] 2.5 `it_should_record_that_a_needs_human_report_waits_on_something_else`: neither → `Waiting{Other}`
- [x] 2.6 `it_should_carry_history_details_in_the_timeline`: timeline JSON carries `details`, null when none
- [x] 2.7 `should say a gate, a session and a failed run with their phase`
- [x] 2.8 `should say a reported outcome with its phase`
- [x] 2.9 `should say how a stalled agent ended`
- [x] 2.10 `should say what a stop for you waits on`
- [x] 2.11 `should say what a stop for you waits on from its note when it has no details`
- [x] 2.12 `should say other events in a few words`
- [x] 2.13 `should show the phase badge before the words of a text row`

## 3. Infrastructure adapters (TDD)

### Files
- [x] 3.1 `it_should_read_a_history_entry_stored_without_details`
- [x] 3.2 `it_should_store_history_details_only_when_set`

## 4. Verification

- [x] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui`
- [x] 4.2 Manual (agent): `npm run dev:fake` in `apps/desktop` and check the Activity column with the Playwright MCP browser: text rows show a phase badge then short words; screenshot
- [ ] 4.3 Manual (human): watch the Activity column in the Tauri window during a real agent run (stall and needs-human rows)
