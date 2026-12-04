# Proposal

## Why

A human cannot see what a task costs, or which phase costs the most. Each agent log already ends with what the run used (tokens and cost), but nothing reads it.

## What Changes

- Each `session` entry of the timeline (`factory log <task>`, `GET …/timeline`) gains `usage`: `{cost_usd, output_tokens, cache_write_tokens}`, read from the final `result` line of the session's log, or null when the log has none (run at work, killed, timed out, log cut short).
- The task screen's side gains a "Usage" section above "History": one row per phase an agent has worked in, in pipeline order, with the agent run time, the cost and the output and cache-write tokens of all that phase's sessions, and a total row.
- A phase with a session whose cost is unknown shows its cost with a "+" mark and says how many runs have no cost yet.
- The timeline's text form does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-timeline`: session entries carry what the session used, read from its log.
- `desktop-task-screen`: the side shows the usage of each phase above the history.

## Impact

- `factory-core`: the timeline's sessions (domain `timeline.rs`, `TimelineFinder`), `TimelineView`, a tail read of an agent log in `text_files`.
- HTTP API: the timeline JSON gains `usage` on `session` entries (additive; older clients ignore it).
- Desktop: `AgentSession` gains `usage`; `http-factory` maps it; the fake factory seeds it; `TaskAside` gets the new section.
- Stored files: none change. The agent logs are only read; old logs without a `result` line read as `usage: null`.
