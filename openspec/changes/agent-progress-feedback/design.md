# Design

## Review

- `agent_started_at` read from the task's latest `agent started` history entry by the lister, not tracked by the scheduler: the history already has it, and the CLI and board get it the same way.
- Not-ready `problem` on task views from the readiness the scheduler's last pass found (`State::readiness`), not computed per request: readiness costs a `gh auth status`, and passes run after every event and every `pass_interval_secs`.
- `run-failed` is a new event kind, not inferred by clients from `changed`: a client cannot tell a new problem from any other change without keeping the old board.
- Phase-end and readiness notifications are worked out by the app from `agent-finished` and `changed` (no task), not new server events: the task, its timeline and the board already say all of it.
- The log dialog always follows (`?follow=true&name=`), not fetch-then-follow: a finished log streams whole, then `end`, which is the same as a fetch.
- The transcript is parsed in the app, not the server: the server keeps logs opaque, and the raw view stays one toggle away.
- New: TS `readTranscript`, `readMore`, `Transcript`, `TranscriptEntry`, `TranscriptView`, `LogListener`, `Factory.followLog`, `elapsed`, `fullTime`, `phaseEndedNotification`, `readinessNotification`, `NotificationTarget`; Rust `EventKind::RunFailed`, `Task::agent_started_at`, `TaskSummary.agent_started_at`, `TaskView.agent_started_at`. Changed: `clock`, `needOf`/`statusOf`/`schedulerLine`/`sessionSentence`, `Need` (+`queued`, `paused`), `Task` (TS, + `agent_started_at`, `round_cap`), `WaitingNotifier`.
- API: `agent_started_at` on every task view; event kind `run-failed`. CLI: `agent: running since <time>` in `factory status`. Stored files: none.
- Out of scope: the agent's current tool on the board, server-side log tailing, phone notifications, elapsed time in `factory list`.
- Risks: the not-ready `problem` lags readiness by up to one pass; a phase-end notification reads the timeline after `agent-finished`, and if the next session already started it describes the right session anyway (newest session with an end).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Types the change touches
---
classDiagram
  class TaskView { agent_started_at: Option~String~ }
  class TaskSummary { agent_started_at: Option~DateTime~ }
  class EventKind { RunFailed }
  class Factory { followLog(project, slug, name, listener) }
  class Transcript { summary; entries }
  class TranscriptEntry { text | tool | raw }
  class WaitingNotifier { start(open) }
  class NotificationTarget { project; task? }
  TaskSummary --> TaskView
  Transcript --> TranscriptEntry
  WaitingNotifier --> NotificationTarget
  class TaskView:::changed
  class TaskSummary:::changed
  class EventKind:::changed
  class Factory:::changed
  class Transcript:::new
  class TranscriptEntry:::new
  class WaitingNotifier:::changed
  class NotificationTarget:::new
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
```

```mermaid
---
title: Notifications after an event
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant N as WaitingNotifier
  end
  box rgb(212,245,212) New
    participant P as phaseEndedNotification
  end
  box Unchanged
    participant S as server events
    participant F as Factory
    participant OS as SystemNotifications
  end
  S->>N: {project, task, kind}
  alt waits-on-human
    N->>F: board()
    N->>OS: show(waitingNotification)
  else agent-finished
    N->>F: board(), timeline(project, task)
    N->>P: (project, task, timeline)
    P-->>N: text or null
    N->>OS: show(text)
  else run-failed
    N->>F: board()
    N->>OS: show("No agent started: problem")
  else changed, task null
    N->>F: board()
    N->>OS: show(readinessNotification) if readiness flipped
  end
```

## Types & Signatures

```rust
// crates/factory-core/src/domain/task/task.rs
impl Task {
    /// The time of the latest `agent started` history entry.
    pub fn agent_started_at(&self) -> Option<DateTime<Utc>>;
}

// crates/factory-core/src/domain/task/task_summary.rs
pub struct TaskSummary { /* … */ pub agent_started_at: Option<DateTime<Utc>> } // Some only while agent_running

// crates/factory-core/src/views/task_view.rs
pub struct TaskView { /* … */ pub agent_started_at: Option<String> } // RFC 3339

// crates/factory-server/src/events.rs
pub enum EventKind { Changed, WaitsOnHuman, AgentStarted, AgentFinished, RunFailed } // "run-failed"

// crates/factory-server/src/scheduler/mod.rs
impl Scheduler {
    fn with_problem(&self, project: &str, task: TaskView) -> TaskView; // + not-ready message from State::readiness
}
```

```ts
// apps/desktop/src/api/factory.ts
export interface Task { /* … */ agent_started_at: string | null; round_cap: number | null }
export interface LogListener { line(text: string): void; end(): void; fail(message: string): void }
export interface Factory { /* … */ followLog(project: string, slug: string, name: string, listener: LogListener): () => void }

// apps/desktop/src/api/server-events.ts
kind: "changed" | "waits-on-human" | "agent-started" | "agent-finished" | "run-failed";

// apps/desktop/src/api/system-notifications.ts
export interface NotificationTarget { project: string; task: string | null } // replaces TaskTarget

// apps/desktop/src/app/time.ts
export function clock(iso: string, now: Date): string;   // "11:42" | "3 Dec 11:42" | "28 Nov 2025 09:15"
export function fullTime(iso: string): string;           // title: full date and time to the second
export function elapsed(iso: string, now: Date): string; // "<1 min" | "23 min" | "1 h 05 min"

// apps/desktop/src/board/task-text.ts
export type Need = /* … */ | "queued" | "paused";
export type QueueEntry = SchedulerStatus["queue"][number] & { place: number; of: number };
export function queueEntry(status: SchedulerStatus | null, project: string, slug: string): QueueEntry | null;
export function needOf(task: Task, readiness: Readiness, queued?: QueueEntry | null): Need;
export function statusOf(task: Task, readiness: Readiness, now: Date, queued?: QueueEntry | null): { text: string; tone: Tone };
export function schedulerLine(status: SchedulerStatus, project: string, slug: string, task: Task, now: Date): { text: string; danger: boolean } | null;
export function sessionSentence(session: AgentSession, running: boolean, now: Date): string;

// apps/desktop/src/task/agent-transcript.ts
export interface ToolCall { kind: "tool"; id: string; name: string; summary: string; input: unknown; result: { text: string; error: boolean } | null }
export type TranscriptEntry = { kind: "text"; text: string } | ToolCall | { kind: "raw"; text: string };
export interface SessionSummary { seconds: number | null; turns: number | null; cost: number | null; error: boolean }
export interface Transcript { summary: SessionSummary | null; entries: TranscriptEntry[] }
export function readTranscript(lines: string[]): Transcript;
export function readMore(transcript: Transcript, lines: string[]): Transcript; // adds new lines without re-reading the log
export function summaryLine(summary: SessionSummary): string;

// apps/desktop/src/task/TranscriptView.tsx
export function TranscriptView({ transcript, live }: { transcript: Transcript; live: boolean }): JSX.Element;

// apps/desktop/src/app/phase-notification.ts
export function phaseEndedNotification(task: Task, timeline: TimelineEntry[]): string | null; // body
// apps/desktop/src/app/readiness-notification.ts
export function readinessNotification(before: Readiness, after: Readiness): string | null;      // body
```

## Call Stack

- Task view: `TaskLister::summarise(task)` → `agent_running = locks.is_running` → `agent_started_at = agent_running.then(|| task.agent_started_at()).flatten()` → `TaskView::from(summary)`; server `Scheduler::with_problems(project, reply)` → `with_problem` → recorded problem, else `state.readiness[project]` not ready and `waits_on == agent && !agent_running` → `not_ready_message(project, readiness)`.
- run-failed: `Scheduler::drive` → error → `remember_problem(starting, error)` → if recorded: `publish(key, Changed)` (as today) then `publish(key, RunFailed)`.
- CLI: `TaskView` `Display` → `agent:        running since <agent_started_at>` | `running`.
- Board: `Board` → `useScheduler()` → `TaskCard({task, readiness, queued: queueEntry(status, project, slug)})` → `statusOf(task, readiness, now, queued)` → agent: `"Agent is <work>" + (agent_started_at ? " · " + elapsed(...) : "")`.
- Logs tab: `schedulerLine(status, project, slug, task, now)`; rows `clock(at, now)` with `title={fullTime(at)}`; session `sessionSentence(entry, running, now)` → `"running for " + elapsed(entry.at, now)`.
- Log dialog: `LogDialog` → `factory.followLog(project, slug, log, {line, end, fail})` → `HttpFactory`: `EventSource(…/logs?follow=true&name=<log>)`, message → `line`, `end` event → `end` and close, error → `fail` and close → state `lines[]`, `transcript = readMore(transcript, [line])`, `live` → `TranscriptView` | raw `<pre>`; unmount → stop.
- Notifier: `createWaitingNotifier(events, factory: Pick<Factory, "board" | "timeline">, notifications)` → `start(open)` → reads board once to seed readiness → per event as in the diagram; `App` `open(target)` → `target.task ? task screen : board of target.project`.

## Test Plan

### Behaviour tests

Server (Rust):
1. `it_should_give_the_start_of_the_session_at_work` (core API, list/status): `agent_started_at` is the latest `agent started` entry while a run lock is held.
2. `it_should_give_no_start_when_no_agent_runs`: null without a run lock, also with past sessions.
3. `it_should_show_running_since_in_the_status_text` (CLI view): `agent:        running since 2026-12-03T18:02:00+00:00`.
4. `it_should_give_a_task_of_a_project_not_ready_its_problem` (scheduler, `with_problems`): task and board views carry the `project-not-ready` message.
5. `it_should_prefer_the_recorded_problem_over_not_ready` (scheduler).
6. `it_should_give_no_not_ready_problem_to_a_running_or_human_task` (scheduler).
7. `it_should_publish_run_failed_after_changed_when_a_run_fails` (scheduler events): `changed`, `run-failed`.
8. `it_should_not_publish_run_failed_when_the_project_is_not_ready` (scheduler events).

Desktop, time and status (TypeScript):
9. `it("should say a time of today as hours and minutes")` (time).
10. `it("should say a time of an earlier day with its date and time")`.
11. `it("should say a time of an earlier year with its year")`.
12. `it("should say elapsed times under a minute, in minutes and in hours")`.
13. `it("should add the elapsed time to an agent's status line")` (task-text).
14. `it("should say a queued task's place in the queue")` (task-text): need queued, not waiting on you.
15. `it("should say a paused task waits for the scheduler")` (task-text).
16. `it("should show for how long the agent has worked on a card")` (TaskCard).
17. `it("should show a queued card's place from the scheduler")` (Board).
18. `it("should say for how long an agent has been at work in the Logs tab")` (LogsTab).
19. `it("should say a running session is running for its elapsed time")` (LogsTab).
20. `it("should show yesterday's entries with their date and time")` (LogsTab).

Desktop, transcript:
21. `it("should read assistant text and tool calls in order")` (agent-transcript).
22. `it("should attach a tool result to its call")`.
23. `it("should mark a failed tool result")`.
24. `it("should leave out system messages and unknown blocks")`.
25. `it("should keep a line that is not JSON as raw")`.
26. `it("should summarise a tool call by what it works on")` (Bash, Read, Grep, WebFetch, Task, unknown, cut at 120).
27. `it("should read the session summary from the result")` + `summaryLine` "1m 15s · 52 turns · $1.84".
28. `it("should show the transcript of a session log")` (LogDialog, fake factory).
29. `it("should open a tool call to its input and result")` (LogDialog).
30. `it("should show the raw log when Raw is on")` (LogDialog).
31. `it("should add lines of a session at work as they come and say Live")` (LogDialog).
32. `it("should stop following when closed")` (LogDialog).
33. `it("should keep what was read when following fails")` (LogDialog).

Desktop, notifications:
34. `it("should notify a phase that passed with the new phase")` (waiting-notifier).
35. `it("should notify a failed gate round with its round")`.
36. `it("should notify a session that reported nothing")`.
37. `it("should not notify an ended phase that waits on the human")`.
38. `it("should not notify an ended phase whose run failed")`.
39. `it("should notify a failed run with the task's problem")`.
40. `it("should notify a project that stopped being ready")`.
41. `it("should notify a project that became ready again")`.
42. `it("should not notify a project's readiness on the first read")`.
43. `it("should open a project's board from a readiness notification")` (App).

### Infrastructure tests

`HttpFactory` (fetch / EventSource):
44. `it("should follow a log by name and pass each line, then end")` (http-factory): URL `…/logs?follow=true&name=<log>`, `end` closes the stream.
45. `it("should fail and close when the log stream errors")`.

Fake factory:
46. `it("should follow a fake log line by line, then end")` (fake-factory).

Server events (Rust, SSE):
47. `it_should_stream_run_failed_as_its_kind` (events route): the event's data has `"kind": "run-failed"`.
