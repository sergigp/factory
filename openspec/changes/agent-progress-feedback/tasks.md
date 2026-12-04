# Tasks

Tracks for parallel work after the skeleton: **[server]** (Rust), **[board]** (times, status, notifications), **[log]** (transcript, log dialog, following). Each track ticks only its own tasks.

## 1. Walking skeleton

- [x] 1.1 Create every type and signature in design.md's ## Types & Signatures, in the files it names, with trivial bodies (no `todo!()`/`throw`): Rust `Task::agent_started_at` (returns `None`), `TaskSummary.agent_started_at` and `TaskView.agent_started_at` (filled `None`, fixtures updated), `EventKind::RunFailed` (`"run-failed"`, never published yet); TS `Task.agent_started_at`/`round_cap` (HTTP and fake fill them, fake seeds null), `LogListener`, `Factory.followLog` (HTTP and fake: call `end()` at once), `"run-failed"` in `ServerEvent`, `NotificationTarget` replacing `TaskTarget` (`task: string | null`; clicks with `task: null` ignored for now), `elapsed`/`fullTime` (return ""), `Need` `queued`/`paused` (never derived yet), `QueueEntry`/`queueEntry` (returns null), the new `now`/`queued`/`task` parameters on `statusOf`/`needOf`/`schedulerLine`/`sessionSentence` passed by their callers, `agent-transcript.ts` (`readTranscript` returns no summary and no entries, `summaryLine` returns ""), an empty `TranscriptView`, `phaseEndedNotification`/`readinessNotification` (return null), and the notifier taking `Pick<Factory, "board" | "timeline">`. Done when `scripts/run-tests.sh --lint --rust --web` passes with no new tests.

## 2. Behaviour (TDD)

- [x] 2.1 [server] `it_should_give_the_start_of_the_session_at_work`: `agent_started_at` is the latest `agent started` history entry while a run lock is held.
- [x] 2.2 [server] `it_should_give_no_start_when_no_agent_runs`: null without a run lock, also with past sessions.
- [x] 2.3 [server] `it_should_show_running_since_in_the_status_text`: `agent:        running since <rfc3339>`.
- [x] 2.4 [server] `it_should_give_a_task_of_a_project_not_ready_its_problem`: task and board views carry the `project-not-ready` message.
- [ ] 2.5 [server] `it_should_prefer_the_recorded_problem_over_not_ready`.
- [ ] 2.6 [server] `it_should_give_no_not_ready_problem_to_a_running_or_human_task`.
- [ ] 2.7 [server] `it_should_publish_run_failed_after_changed_when_a_run_fails`: events `changed`, `run-failed`.
- [ ] 2.8 [server] `it_should_not_publish_run_failed_when_the_project_is_not_ready`.

- [ ] 2.9 [board] `it("should say a time of today as hours and minutes")`: "11:42".
- [ ] 2.10 [board] `it("should say a time of an earlier day with its date and time")`: "3 Dec 18:02".
- [ ] 2.11 [board] `it("should say a time of an earlier year with its year")`: "28 Nov 2025 09:15".
- [ ] 2.12 [board] `it("should say elapsed times under a minute, in minutes and in hours")`: "<1 min", "23 min", "1 h 05 min".
- [ ] 2.13 [board] `it("should add the elapsed time to an agent's status line")`: "Agent is building · 23 min"; without `agent_started_at` "Agent is building".
- [ ] 2.14 [board] `it("should say a queued task's place in the queue")`: need queued, "Waiting for an agent: 2 of 3 in the queue", not waiting on you.
- [ ] 2.15 [board] `it("should say a paused task waits for the scheduler")`: need paused, "Waiting: the scheduler is paused".
- [ ] 2.16 [board] `it("should show for how long the agent has worked on a card")` (TaskCard): "Agent is building · 1 h 05 min".
- [ ] 2.17 [board] `it("should show a queued card's place from the scheduler")` (Board).
- [ ] 2.18 [board] `it("should say for how long an agent has been at work in the Logs tab")`: "An agent has been at work for 23 min.".
- [ ] 2.19 [board] `it("should say a running session is running for its elapsed time")`: "Building agent: running for 5 min".
- [ ] 2.20 [board] `it("should show yesterday's entries with their date and time")` (LogsTab, with the full time as title).
- [ ] 2.21 [board] `it("should notify a phase that passed with the new phase")`.
- [ ] 2.22 [board] `it("should notify a failed gate round with its round")`.
- [ ] 2.23 [board] `it("should notify a session that reported nothing")`.
- [ ] 2.24 [board] `it("should not notify an ended phase that waits on the human")`.
- [ ] 2.25 [board] `it("should not notify an ended phase whose run failed")`.
- [ ] 2.26 [board] `it("should notify a failed run with the task's problem")`.
- [ ] 2.27 [board] `it("should notify a project that stopped being ready")`.
- [ ] 2.28 [board] `it("should notify a project that became ready again")`.
- [ ] 2.29 [board] `it("should not notify a project's readiness on the first read")`.
- [ ] 2.30 [board] `it("should open a project's board from a readiness notification")` (App).

- [ ] 2.31 [log] `it("should read assistant text and tool calls in order")`.
- [ ] 2.32 [log] `it("should attach a tool result to its call")`.
- [ ] 2.33 [log] `it("should mark a failed tool result")`.
- [ ] 2.34 [log] `it("should leave out system messages and unknown blocks")`.
- [ ] 2.35 [log] `it("should keep a line that is not JSON as raw")`.
- [ ] 2.36 [log] `it("should summarise a tool call by what it works on")`: Bash, Read, Grep, WebFetch, Task, unknown, cut at 120 with "…".
- [ ] 2.37 [log] `it("should read the session summary from the result")`: `summaryLine` "1m 15s · 52 turns · $1.84".
- [ ] 2.38 [log] `it("should show the transcript of a session log")` (LogDialog, fake factory).
- [ ] 2.39 [log] `it("should open a tool call to its input and result")`.
- [ ] 2.40 [log] `it("should show the raw log when Raw is on")`.
- [ ] 2.41 [log] `it("should add lines of a session at work as they come and say Live")`.
- [ ] 2.42 [log] `it("should stop following when closed")`.
- [ ] 2.43 [log] `it("should keep what was read when following fails")`.

## 3. Infrastructure adapters (TDD)

Server events:
- [ ] 3.1 [server] `it_should_stream_run_failed_as_its_kind`: the SSE data has `"kind": "run-failed"`.

HttpFactory:
- [ ] 3.2 [log] `it("should follow a log by name and pass each line, then end")`: `…/logs?follow=true&name=<log>`, `end` closes the stream.
- [ ] 3.3 [log] `it("should fail and close when the log stream errors")`.

Fake factory:
- [ ] 3.4 [log] `it("should follow a fake log line by line, then end")`.

## 4. Verification

- [ ] 4.1 [server] Update `docs/server.md` and `docs/how-it-works.md` (`run-failed`, `agent_started_at`, not-ready `problem`). Verify by reading the changed sections against the specs.
- [ ] 4.2 [board] Update `docs/desktop-app.md` (notifications table, timers, scheduler on cards; drop the "scheduler on screen" gap). Verify by reading against the specs.
- [ ] 4.3 Run `scripts/run-tests.sh --lint --rust --web --web-ui` on the merged branch; all pass.
- [ ] 4.4 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temp dir; with a scratch project that is not ready, plan a task and check `factory status <task>` shows `problem: project '…' is not ready: …`; with the Playwright MCP browser on the served board assert the card's status line, the Logs tab times ("<day> <Mon> HH:MM" for an entry dated yesterday by editing the temp task.json), and the log dialog showing a transcript for a seeded stream-json log with "Raw" toggling (screenshot). Stop the server and delete the temp `FACTORY_HOME`.
- [ ] 4.5 Manual (human): in the desktop window with a real agent run on the lab: the card's timer ticks, the live log dialog follows the session, and notifications appear for an ended phase, a failed run and a project that stops being ready; clicking the readiness one opens that project's board.
