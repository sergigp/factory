# Tasks

## 1. Walking skeleton

- [x] 1.1 Create every type and signature in design.md's ## Types & Signatures, in the files it names, wired end to end with trivial bodies (no `todo!()`): `domain/task_log` (`TaskLogEntry`, `TaskLogEvent`, `LoggedCheck`, `Timeline`, `TimelineEntry`, `SessionStart`), `TaskLogRepository` + `FileTaskLogRepository` (append does nothing, list returns empty), `FactoryPaths::agent_logs_dir` / `factory_log`, `TimelineFinder` in `Services`, `TaskLogRepository` passed to `TaskRunner` and `TaskAdvancer` in wiring, `Query::Timeline` / `Reply::Timeline` / `TimelineView`, the `GET …/timeline` route, `factory log <task>` verb, and in the app `TimelineEntry`, `SchedulerStatus`, `Factory.timeline` / `Factory.scheduler` (HTTP and fake), `sessionSentence`, `schedulerLine`, an empty `LogsTab`. Done when `scripts/run-tests.sh --lint --rust --web` passes with no new tests.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_show_the_history_of_a_task_as_its_timeline`: the timeline lists the task's history entries.
- [x] 2.2 `it_should_fail_the_timeline_of_a_missing_task`: `not-found` for an unknown slug.
- [x] 2.3 `it_should_log_a_refused_run_without_changing_the_task`: a preflight failure appends `run-failed` and leaves `updated_at` and history alone.
- [ ] 2.4 `it_should_log_nothing_when_the_task_is_already_running`: `already-running` appends nothing.
- [ ] 2.5 `it_should_log_how_a_session_ended`: `session-ended` with the exit sentence and log name shows on the session entry.
- [ ] 2.6 `it_should_show_a_session_once_without_its_agent_started_entry`: `agent started` history entries are dropped from the timeline.
- [ ] 2.7 `it_should_give_a_session_the_outcome_its_agent_reported`: a reported `done` becomes the session's outcome.
- [ ] 2.8 `it_should_give_a_session_no_outcome_when_its_agent_reported_nothing`: a stalled session has a null outcome.
- [ ] 2.9 `it_should_show_a_session_without_an_end_when_none_is_logged`: a session log without `session-ended` has null `ended` and `seconds`.
- [ ] 2.10 `it_should_log_a_failed_gate_round_with_every_check`: `advance` with a failing check appends `gate` with every check and detail.
- [ ] 2.11 `it_should_log_a_passing_gate_round`: a passing gate appends `gate` with `passed` true.
- [ ] 2.12 `it_should_log_nothing_for_a_gate_query`: `factory gate` appends nothing.
- [ ] 2.13 `it_should_put_the_gate_round_before_its_history_entry`: on equal `at`, factory log entries come first.
- [ ] 2.14 `it_should_list_session_logs_from_the_agents_folder_only`: `logs`/`log` read `logs/agents/` only; `factory.jsonl` and old `logs/*.jsonl` are not sessions.
- [ ] 2.15 `it_should_remove_the_factory_log_with_the_task`: removing a task deletes its `logs/factory.jsonl`.
- [ ] 2.16 `it_should_print_a_session_line`: session text form with duration and "reported nothing".
- [ ] 2.17 `it_should_print_a_failed_gate_with_its_checks`: pass/FAIL lines and indented detail.
- [ ] 2.18 `it_should_say_a_task_has_nothing_logged`: `<slug>  nothing logged`.
- [ ] 2.19 `it_should_show_the_timeline_of_a_task` (CLI): `factory log` returns the timeline view.
- [ ] 2.20 `it_should_answer_the_timeline_of_a_task` (HTTP): 200 `{slug, entries}`.
- [ ] 2.21 `it_should_refuse_the_timeline_of_a_missing_task` (HTTP): 404 `not-found`.
- [ ] 2.22 `it("should read the sessions from the timeline")` (http-factory): `task()` builds sessions from `…/timeline` with their outcome.
- [ ] 2.23 `it("should say how a session ended and what it reported")` (task-text).
- [ ] 2.24 `it("should say why no agent started from the scheduler")` (task-text): problem, queue place, paused, running, nothing.
- [ ] 2.25 `it("should switch between the task and its logs")` (TaskScreen): "Task" and "Logs" tabs on every task.
- [ ] 2.26 `it("should list the timeline latest first")` (LogsTab).
- [ ] 2.27 `it("should say why no agent started")` (LogsTab): the scheduler line in danger tone.
- [ ] 2.28 `it("should read the newest session without an end as running")` (LogsTab).
- [ ] 2.29 `it("should open a failed gate round to show its checks")` (LogsTab).
- [ ] 2.30 `it("should show the timeline still when the scheduler cannot be read")` (LogsTab).
- [ ] 2.31 `it("should show a danger notice when the timeline cannot be read")` (LogsTab).
- [ ] 2.32 `it("should show each session's outcome")` (ChecksPanel sessions).

## 3. Infrastructure adapters (TDD)

FileTaskLogRepository:
- [x] 3.1 `it_should_read_back_entries_in_the_order_they_were_appended`: one JSON object per line with `at`, `kind`, `phase`.
- [x] 3.2 `it_should_skip_lines_it_cannot_read`: truncated and unknown-kind lines are skipped.
- [x] 3.3 `it_should_read_no_entries_without_a_factory_log`.

FactoryPaths:
- [x] 3.4 `it_should_put_session_logs_in_the_agents_folder`: `session_log` and its numbering under `logs/agents/`.

## 4. Verification

- [ ] 4.1 Update docs: `docs/how-it-works.md` (task files: `logs/factory.jsonl`, `logs/agents/`; `factory log`), `docs/server.md` (`GET …/timeline`), `docs/desktop-app.md` (Logs tab; drop the "What each agent session ended with" gap). Verify by reading the changed sections against the specs.
- [ ] 4.2 Run `scripts/run-tests.sh --lint --rust --web --web-ui`; all pass.
- [ ] 4.3 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temp dir, init a scratch repository with no planning playbook, add and plan a task; check `factory log <task>` prints a `run failed: cannot run …` line and `factory log --json` its `run-failed` entry; open the served board with the Playwright MCP browser, open the task, click "Logs", and assert "No agent started: …" and the "Could not run: …" row (screenshot). Stop the server and delete the temp `FACTORY_HOME`.
- [ ] 4.4 Manual (human): a real agent run on the lab, then check in the desktop window that the Logs tab shows the session with its outcome and duration, "Open log" opens it, and a failed gate round opens to its output.
