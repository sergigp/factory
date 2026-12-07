# task-timeline Specification

## Purpose
What the factory did with a task, kept on disk next to it so it survives restarts: run failures, agent session ends and gate rounds, merged with the task's history into one timeline a human reads to see why a task is where it is.

## Requirements

### Requirement: Factory log of a task
The system SHALL append what it does with a task to `<project home>/tasks/<slug>/logs/factory.jsonl`, one JSON object per line, each with `at` (RFC 3339), `kind` and `phase` (the task's phase when it happened). Appending SHALL NOT change the task's record: its `updated_at` and history stay as they were. Removing a task SHALL remove its factory log with it.

#### Scenario: Appending leaves the task alone
- **WHEN** an entry is appended to the factory log of a task updated at `2026-12-02T10:00:00Z`
- **THEN** the task's `updated_at` is still `2026-12-02T10:00:00Z` and its history is unchanged

#### Scenario: Removed task
- **WHEN** a cancelled task with a factory log is removed
- **THEN** its `logs/factory.jsonl` is gone

### Requirement: Run failures in the factory log
When a run that held the task fails, readiness included, the system SHALL append `{"kind": "run-failed", "message"}` with the error's message. A run refused because another run holds the task SHALL append nothing.

#### Scenario: Preflight refuses the run
- **WHEN** a task in `planning` is run and `claude` is not installed
- **THEN** its factory log gains a `run-failed` entry with phase `planning` and message "cannot run 'add-due-dates': the agent's command `claude` was not found; install it, or set `command` under [agent] in the config"

#### Scenario: Run stopped with the server
- **WHEN** the server stops while a building agent works on the task
- **THEN** its factory log gains a `run-failed` entry with message "the agent was stopped: the factory is stopping", and no `session-ended` entry

#### Scenario: Already running
- **WHEN** a task is run while another run holds it
- **THEN** its factory log is unchanged

### Requirement: Session ends in the factory log
When an agent's session ends, the system SHALL append `{"kind": "session-ended", "log", "ended", "seconds"}`: the session's log name, how it ended as `agent-runs` says it ("the agent ended", "the agent exited with status <n>", "the agent was killed", "the agent ran out of time and was stopped", "the agent hit the Claude usage limit[, which resets at <time>]") and how long it ran in whole seconds. It SHALL be appended before the run acts on what the agent left.

#### Scenario: Agent exits with an error
- **WHEN** a building agent logging to `20261202T115000Z-building.jsonl` exits with status 1 after 75 seconds
- **THEN** the factory log gains `session-ended` with phase `building`, log `20261202T115000Z-building.jsonl`, ended "the agent exited with status 1" and seconds 75

#### Scenario: Agent hits the usage limit
- **WHEN** a planning agent ends after 2 seconds having hit the usage limit, which resets at 2026-12-04T19:30:00Z
- **THEN** the factory log gains `session-ended` with phase `planning`, ended "the agent hit the Claude usage limit, which resets at 2026-12-04T19:30:00Z" and seconds 2

### Requirement: Gate rounds in the factory log
When `advance` checks a gate, whether the agent or the run asked for it, the system SHALL append `{"kind": "gate", "passed", "checks": [{"name", "passed", "detail"}]}` with every check and its detail as the gate gives it (see `phase-gates`), the phase being the one the gate was checked for. A move that needs no gate, and the `gate` query, SHALL append nothing.

#### Scenario: Failed gate round
- **WHEN** `done` was reported in `building` and `lint` fails
- **THEN** the factory log gains a `gate` entry with phase `building`, `passed` false and every building check, `lint` with its failure detail

#### Scenario: Passing gate round
- **WHEN** `done` was reported in `verification` and the gate passes
- **THEN** the factory log gains a `gate` entry with phase `verification` and `passed` true

#### Scenario: Gate query
- **WHEN** a client reads `factory gate` on a task
- **THEN** its factory log is unchanged

### Requirement: Unreadable factory log lines
Reading a factory log SHALL skip any line that is not a JSON object of a known kind, so a line cut short by a crash or a kind added later does not hide the rest. A task with no factory log SHALL read as having no entries.

#### Scenario: Truncated last line
- **WHEN** a factory log holds a `gate` entry and then `{"at": "2026-12`
- **THEN** the timeline has the gate round and nothing for the truncated line

### Requirement: Timeline query
`factory log <task>` (`timeline`) SHALL return `{slug, entries}`: the task's history entries and its factory log merged, oldest first, by `at`, a factory log entry first on a tie (it is written before the move it explains). It SHALL fail with `not-found` for a missing task. Each entry SHALL have `at`, `phase` and `kind`: `history` (`event`, `from`, `to`, `note`, `details`: the entry's details, see `task-lifecycle` "History details", null when it has none), `session`, `gate` (`passed`, `checks`) or `run-failed` (`message`).

#### Scenario: Merged by time
- **WHEN** a task was started at 11:49, its run failed at 11:50, and its building gate failed at 12:04
- **THEN** the timeline is the `history` entry `started`, the `run-failed` entry, then the `gate` entry, with the `history` entry `gate failed` after the `gate` entry

#### Scenario: Missing task
- **WHEN** no task has that slug
- **THEN** the timeline fails with code `not-found` and "task 'ghost' not found"

#### Scenario: Details in the timeline
- **WHEN** a task's building agent exited with status 1 without reporting an outcome
- **THEN** its timeline has the `history` entry `agent stalled` with `details` `{"kind": "agent-stalled", "exit": "failed"}`, and its `started` entry has `details` null

### Requirement: Sessions in the timeline
Each agent session log of the task SHALL be one `session` entry at the time its log name says it started, with `log`, `ended` and `seconds` from its `session-ended` entry (both null without one), and `outcome`. History entries `agent started` SHALL NOT be listed: the session stands for them.

#### Scenario: Session at work
- **WHEN** a building agent started at 11:50 and has not ended
- **THEN** the timeline has a `session` entry at 11:50 with log `20261202T115000Z-building.jsonl`, `ended` null, `seconds` null and `outcome` null, and no `agent started` entry

### Requirement: Session outcome
A session's `outcome` SHALL be what its agent reported: from the first history entry `reported done`, `reported plan-gap`, `reported needs-human` or `needs-human` at or after the session started and no later than its `session-ended` entry, or else before the next session started. It SHALL be `done`, `plan-gap`, `needs-human`, or null when the agent reported nothing.

#### Scenario: Agent reported done
- **WHEN** a building session started at 11:50, its agent reported `done` at 12:03 and the session ended at 12:03
- **THEN** its `outcome` is `done`

#### Scenario: Agent ended without reporting
- **WHEN** a session ended with "the agent ran out of time and was stopped" and the task recorded `agent stalled`
- **THEN** its `outcome` is null and its `ended` is "the agent ran out of time and was stopped"

### Requirement: Timeline text form
As text, the timeline SHALL print one line per entry, oldest first, as `YYYY-MM-DD HH:MM:SS  [<phase>]  <what>`: a history entry's `<what>` as `history` prints it, a session as `session <log>: <ended or "no end recorded">[, <m>m <s>s], reported <outcome or "nothing">`, a run failure as `run failed: <message>`, a gate as `gate passed` or `gate failed` followed by its checks. The duration SHALL be left out when the session has none recorded. A task with no entry SHALL print `<slug>  nothing logged`.

#### Scenario: Session line
- **WHEN** a building session logging to `20261202T115000Z-building.jsonl` exited with status 1 after 75 seconds and reported nothing
- **THEN** its line ends `[building]  session 20261202T115000Z-building.jsonl: the agent exited with status 1, 1m 15s, reported nothing`

#### Scenario: Failed gate lines
- **WHEN** a building gate failed on `lint` with detail "`cargo clippy` failed:\nwarning: unused"
- **THEN** it prints `[building]  gate failed`, then one line per check, `    pass  build`, `    pass  test`, `    FAIL  lint`
- **AND** after the failed check its detail, "`cargo clippy` failed:" and `warning: unused`, each line indented 10 spaces

### Requirement: Session usage
Each `session` entry SHALL have `usage`: what the session used, from the last line of its log that is a JSON object with `type` `result`, as `{cost_usd, output_tokens, cache_write_tokens}` from its `total_cost_usd`, `usage.output_tokens` and `usage.cache_creation_input_tokens`. `usage` SHALL be null when the log has no such line in its last 256 KiB, or that line lacks one of the fields. The timeline's text form SHALL NOT show it.

#### Scenario: Session that ended with a result
- **WHEN** a building session's log ends with `{"type":"result","total_cost_usd":1.04,"usage":{"output_tokens":9982,"cache_creation_input_tokens":59690,"cache_read_input_tokens":1832900}}`
- **THEN** its `session` entry has `usage` `{"cost_usd": 1.04, "output_tokens": 9982, "cache_write_tokens": 59690}`

#### Scenario: Session at work
- **WHEN** a building agent started at 11:50 and its log has no `result` line yet
- **THEN** its `session` entry has `usage` null

#### Scenario: Result line cut short
- **WHEN** a session's log ends with `{"type":"result","total_cost_usd":1.` and no other `result` line
- **THEN** its `session` entry has `usage` null

#### Scenario: Text form unchanged
- **WHEN** a session with usage is printed by `factory log <task>` as text
- **THEN** its line is the same as without usage

### Requirement: Project activity
The factory SHALL answer the activity of a project: the timeline entries (see "Timeline query") of every task of the project, closed and cancelled ones included, merged newest first, each with the slug (`task`) and title (`title`, null while untitled) of its task. Questions asked and answered SHALL appear as the history entries that record them (`needs-human`, `answered`). Session entries SHALL carry no `usage`. The activity SHALL hold at most `limit` entries (1 to 200, 50 when not given), and with `before` only entries strictly older than that time. A `limit` outside 1–200 SHALL be refused with `invalid-input` "limit must be between 1 and 200, not <n>", a `before` that is not an RFC 3339 time with `invalid-input` "before must be an RFC 3339 time, not '<value>'".

#### Scenario: Newest first across tasks
- **WHEN** task `add-due-dates` (title "Add due dates") was created at 10:00 and task `json-output` (no title) was created at 11:00, and the activity is read
- **THEN** the entries are the `history` entry `created` of `json-output` with `title: null`, then the `history` entry `created` of `add-due-dates` with `title: "Add due dates"`

#### Scenario: A page before a time
- **WHEN** the activity is read with `limit=1` and `before` the time of the newest entry
- **THEN** it holds only the next older entry

#### Scenario: Limit out of range
- **WHEN** the activity is read with `limit=0`
- **THEN** it is refused with `invalid-input` "limit must be between 1 and 200, not 0"

#### Scenario: Unreadable before
- **WHEN** the activity is read with `before=yesterday`
- **THEN** it is refused with `invalid-input` "before must be an RFC 3339 time, not 'yesterday'"
