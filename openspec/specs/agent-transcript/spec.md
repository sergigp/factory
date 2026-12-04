# agent-transcript Specification

## Purpose
How the front end shows what an agent session did: it reads the session's stream-json log, line by line as it is written, as a transcript a human can follow.

## Requirements

### Requirement: Transcript entries
The app SHALL read each line of a session log as one stream-json message, in order: an assistant message's `text` blocks as agent text, its `tool_use` blocks as tool calls, a user message's `tool_result` blocks as the result of the tool call with the same id, and the `result` message as the session's summary. Other messages, and other blocks, SHALL be left out.

#### Scenario: Text then a tool call and its result
- **WHEN** a log has an assistant message with text "Reading the plan." and a `tool_use` `Read` with id `t1`, then a user message with a `tool_result` for `t1` whose content is "# Tasks"
- **THEN** the transcript shows the text "Reading the plan.", then one tool call `Read` whose result is "# Tasks"

#### Scenario: System message left out
- **WHEN** a log starts with a `system` `init` message
- **THEN** the transcript shows nothing for it

### Requirement: Lines that are not stream-json
A line that is not a JSON object SHALL be shown as is, in its place, and an empty line SHALL be left out.

#### Scenario: Plain text line
- **WHEN** a log has the line "claude: command not found"
- **THEN** the transcript shows "claude: command not found" as is

### Requirement: Tool call line
A tool call SHALL be shown on one line as its name and what it works on: for `Bash` its `command`; for `Read`, `Write`, `Edit` and `MultiEdit` its `file_path`; for `Grep` and `Glob` its `pattern`; for `WebFetch` its `url`; for `Task` and `Agent` its `description`; for any other tool its input as compact JSON. The line SHALL be cut to 120 characters, ending with "…" when cut, and only its first line kept.

#### Scenario: Bash
- **WHEN** an agent calls `Bash` with command "cargo test -p factory-core"
- **THEN** its line reads "Bash" and "cargo test -p factory-core"

#### Scenario: Unknown tool
- **WHEN** an agent calls `mcp__x__y` with input `{"a": 1}`
- **THEN** its line reads "mcp__x__y" and `{"a":1}`

### Requirement: Tool call detail
A tool call line SHALL open, and close again, to show its whole input as indented JSON and its whole result text. A tool call SHALL be closed when shown. A result whose `is_error` is true SHALL mark its line as failed in danger tone; a tool call with no result yet SHALL be marked as at work.

#### Scenario: Failed command
- **WHEN** a `Bash` call's result has `is_error` true and content "exit code 101"
- **THEN** its line is in danger tone, and opened shows "exit code 101"

#### Scenario: No result yet
- **WHEN** the newest tool call of a session at work has no result
- **THEN** its line says it is at work

### Requirement: Session summary
When the log has a `result` message, the transcript SHALL start with a summary of it: its duration from `duration_ms` as the Logs tab says durations, "<n> turns" from `num_turns`, and the cost from `total_cost_usd` as "$<amount to 2 decimals>", each left out when missing, and "ended in an error" when `is_error` is true.

#### Scenario: Summary
- **WHEN** a log's `result` has `duration_ms` 75000, `num_turns` 52 and `total_cost_usd` 1.8437
- **THEN** the transcript starts with "1m 15s · 52 turns · $1.84"

### Requirement: Raw log
The session dialog SHALL offer a "Raw" toggle that shows the log as it is instead of the transcript, and back.

#### Scenario: Raw
- **WHEN** the user turns "Raw" on
- **THEN** the dialog shows the log's lines as they are

### Requirement: Following a session
The session dialog SHALL read its log by following it (see `live-events`): lines are added to the transcript as they come, "Live" is shown until the stream's `end`, and the dialog keeps the newest line in view while the user has not scrolled up. Closing the dialog SHALL stop following. A failure to follow SHALL be shown as a danger notice, with what was read so far kept.

#### Scenario: Session at work
- **WHEN** the user opens the log of a session at work and its agent then calls a tool
- **THEN** the tool call is added to the dialog without reopening it, and "Live" is shown

#### Scenario: Session over
- **WHEN** the user opens the log of a session that is over
- **THEN** the whole transcript is shown and "Live" is not
