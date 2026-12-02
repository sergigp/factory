# Proposal

## Why

The scheduler only looks at the queue when something happens on the server, so a task freed outside it (another process releasing its run lock, tasks readable again after a failure) waits for an unrelated event. Around it, three smaller defects confuse users: a manual run silently takes a place among `max_agents`, `run` on a stopping server is reported as an unexpected `internal` error, and `--project` on `run`/`scheduler` hides why a project is still paused and lists other projects' pauses.

## What Changes

- The scheduler also makes a pass on a timer, every `[server] pass_interval_secs` seconds (new `server.toml` key, default 10, from 1 to 3600; anything else refused when the server starts), on top of the passes it makes today.
- A run started by name (`run <task>`) keeps taking a place among `max_agents`: it jumps the queue, it does not add a place. The specs and docs now say so plainly (behaviour unchanged).
- **BREAKING (error code)**: `run` while the server is stopping is refused with the new code `server-stopping`, HTTP 503, instead of `internal` (500). Same message.
- `factory scheduler status --project <p>` also keeps only `<p>` in `paused_projects`.
- `factory run` (no task) and `factory scheduler resume` with `--project <p>` print, without `--json`, a note on stderr when `<p>` stays paused because every project is paused; the `run` help text says it resumes only the named project.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `scheduler`: passes are also made on a timer; a run started by name takes a place among `max_agents` (stated explicitly); stopping refuses `run` with `server-stopping`.
- `server-runtime`: `server.toml` gains `[server] pass_interval_secs`, and 0 or more than 3600 is refused.
- `http-api`: `server-stopping` maps to 503.
- `cli`: `scheduler status --project` filters `paused_projects`; `run`/`scheduler resume --project` note a project that stays paused; success output allows that note on stderr.

## Impact

- `crates/factory-server`: `server.rs` (pass loop), `server_config.rs` (new key), `scheduler/mod.rs` (stopping refusal code), `http/error.rs` (503 mapping).
- `crates/factory-core`: the new error code constant.
- `crates/factory-cli`: `cli/scheduler.rs` (status filter, note), `cli/run.rs`, `cli/mod.rs` (help text), `main.rs` (printing the note).
- Docs: `README.md` (error codes, `server.toml`), `docs/server.md`, `docs/how-it-works.md`.
- Clients: the desktop app shows refusals by message, no change; anything matching `internal` on a stopping server must match `server-stopping`.
- Stored files: `server.toml` gains an optional key; existing files are read as before (missing key = 60).

```mermaid
---
title: Modules the change touches
---
flowchart LR
  subgraph factory-core
    errors[shared errors]:::changed
  end
  subgraph factory-server
    server[server pass loop]:::changed
    config[server config]:::changed
    sched[scheduler]:::changed
    httperr[http error mapping]:::changed
    router[http router]
  end
  subgraph factory-cli
    clisched[scheduler verbs]:::changed
    clirun[run verb]:::changed
    main[main / help]:::changed
  end
  desktop[desktop app]
  config --> server --> sched
  sched --> errors
  router --> sched
  router --> httperr
  clirun --> clisched
  main --> clirun
  desktop --> router
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
```
Colours: green = new, yellow = changed, red = removed, plain = unchanged.
