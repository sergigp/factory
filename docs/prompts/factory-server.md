# Prompt: build the factory server, one subagent per step

Paste this into a fresh session at the repository root, on a clean working tree.

---

Build the factory server designed in `docs/server.md`, following its "Order of work". You are the **orchestrator**: you keep the plan and the progress, and you hand each step to a subagent, so your own context stays small for the whole run.

## How you work

- **Read only `docs/server.md` and this prompt yourself.** Do not read source files: subagents do that and report back. If you need to know something about the code, ask a subagent (an `Explore` agent for a question, the step's builder for its own work).
- **One step at a time, in order.** Each step needs the one before it.
- **Per step:**
  1. **Build.** Spawn a `general-purpose` subagent with the step's brief below, plus the common rules. Paste the brief whole; it is all the subagent knows.
  2. **Check.** Run the step's "done when" commands yourself, and only those. Output you do not need, keep out: `cargo test 2>&1 | tail -30`.
  3. **Review.** Spawn a fresh `general-purpose` subagent that did not build it. Give it the brief, the "done when" list, and `git diff main...HEAD -- . ':!*.lock'` to read itself. Ask for a list of where the work misses the brief, breaks a common rule, or has a bug, each with file and line, and nothing else. Tell it not to edit.
  4. **Fix.** Send the real problems back to the builder with `SendMessage` (it still has its context). Repeat 2 to 4 at most twice; if it still fails, stop and tell the user.
  5. **Commit** with the `git-commit` skill: one commit per step, on the branch `factory-server`. Then tick the step in `docs/prompts/factory-server-progress.json` (below) and commit that with it.
- **When a builder hits a question the brief and `docs/server.md` do not answer** and that changes the design (an API shape, a behaviour a user sees), stop the run and ask the user. Do not let it guess. Small internal choices are the builder's.
- **Resuming:** at the start, read `docs/prompts/factory-server-progress.json`. Skip the steps marked done. If it does not exist, create the branch `factory-server` from `main` and write the file:

```json
{ "branch": "factory-server", "steps": { "1": "todo", "2": "todo", "3": "todo", "4": "todo", "5": "todo", "6": "todo" } }
```

Values are `todo`, `done` or `blocked: <why>`.

- **At the end:** a short report to the user. Per step: what was built, the commit, anything left out or blocked. And what the user must do by hand (step 5: install on the lab).

## Common rules (paste into every builder's brief)

- Read `docs/server.md` first: it is the design. Read `CLAUDE.md`, `README.md` and the code you touch before changing it.
- Rust: follow the `rust-architect` skill. TypeScript: the `typescript-architect` skill. Match the existing shape of the code: thin commands over core services, views in `factory-core/src/views`, tests next to the code they test.
- Do not change the rules (phases, transitions, gates, caps, outcomes), the task files' format, the agent skills (`skills/`) or the playbooks.
- Do not change any message the user reads, or the CLI's `--json` output, unless the brief says so. The error codes are a contract.
- `cargo build`, `cargo test` and `cargo clippy --all-targets -- -D warnings` pass at the workspace root before you report.
- Keep docs true: when you change something a doc in `docs/` or `README.md` describes, update it. Mark the step done in `docs/server.md` "Order of work".
- Do not commit; the orchestrator does. Do not push.
- Report back in under 30 lines: what you built (files), the decisions you took that the brief did not, what you left out, and the output of the done-when commands (tails only).

## Step 1: one API in the core

Goal: every verb of the CLI goes through one entry point in `factory-core`, so a server can later call the same thing. A refactor: nothing a user sees changes.

- Add an `api` module to `factory-core`: a `Command` per verb that changes state (`init`, `add`, `plan`, `build`, `feedback`, `answer`, `close`, `cancel`, `remove`, `report`, `advance`, `question add`, `finding add`, `finding fixed`) and a `Query` per verb that reads (`projects`, `config`, `list`, `list --all`, `status`, `history`, `gate`, `instructions`, `question list`, `finding list`). Inputs are plain serde types; outputs are the existing views; errors are the existing coded errors (`code()`).
- One function (or a small type) takes a project selector (current directory, or `--project <name>`) and a `Command`/`Query`, opens the services as `wiring` does today and calls the service.
- `run` is not part of it yet: it stays as it is in the CLI.
- Every CLI command calls the new API instead of the services. The CLI keeps argument parsing and printing only.
- **Done when:** the three cargo commands pass; every existing CLI test passes unchanged (no edits to their expectations); a test per `Command` and `Query` in the core goes through the API with real files in a temp dir; the CLI's tests (in `crates/factory-cli/src/cli/`) have no assertion changed, which the reviewer checks in the diff.

## Step 2: `factory serve`, without agents

Goal: a server that serves the step 1 API, and a CLI that is its client.

- New crate `crates/factory-server` (a default workspace member): `axum` on `tokio`. Routes as in the API table of `docs/server.md`, under `/api/v1`. Bodies are the views; errors `{ error, code }` with the HTTP status mapping from the doc. A failed gate and an `advance` that did not move the task are a 200 with their view, plus a field the client uses to exit 1.
- `GET /plan`: the files under the task's `plan` path (from the config), relative path and content each. `GET /logs`: the list of session logs and, by name, one log's content. No following yet.
- `GET /events`: Server-Sent Events, `{ project, task, kind }`, sent after each successful command. Kinds: `changed`, `waits-on-human` (the task's `waits_on` became `human`).
- `factory serve [--listen <addr>]…`: repeatable, default `127.0.0.1:7777`. Refuse `0.0.0.0` and `::` with a message saying to listen on the tailnet address.
- The CLI becomes a client with `ureq`. Server address: `FACTORY_SERVER`, else `server` in `~/.config/factory/client.toml`, else `http://127.0.0.1:7777`. When the address is that default and nothing answers, start `factory serve` in the background (detached, its log in `~/.factory/server.log`) and retry for up to 3 seconds.
- The client sends its working directory, so a command without `--project` works on the server's machine as today.
- Behind a trait, the CLI has two transports: HTTP, and in-process (calls the step 1 API directly). The binary uses HTTP; the CLI tests use in-process, so they stay fast and unchanged.
- `factory run` stays in-process in the CLI for this step (it talks to the core directly, as today). Say so in `docs/server.md`.
- **Done when:** the three cargo commands pass; server tests start it on an ephemeral port and cover a command, a query, a refusal per HTTP status, the gate's 200, `/plan`, `/logs` and an event received after a command; a test that `0.0.0.0` is refused; by hand: `factory serve &`, then from `/tmp` `factory --project <p> list --json` and `factory projects --json` give the same output as before this branch.

## Step 3: the scheduler

Goal: the server runs agents by itself; nobody has to keep `factory run` open.

- A scheduler in `factory-server`: on start and after every event, every task whose `waits_on` is `agent`, not run-locked, is queued, oldest wait first. Up to `max_agents` run at once (`[server] max_agents` in `~/.factory/server.toml`, default 2). Each runs `TaskRunner` as `factory run <task>` does today, on a blocking thread.
- Pause: for all projects or for one. `POST /scheduler/pause` and `/resume` with an optional `project`; `GET /scheduler` shows the state, the queue and what is running. The paused state is kept in `server.toml`'s folder so it survives a restart. A paused project's running agents finish; nothing new starts.
- `POST …/run`: start that task now, ahead of the queue, even past `max_agents`; refused with the existing codes (`already-running`, `not-ready-to-run`, `no-agent-works`). Returns once the agent started.
- The CLI's `factory run [<task>]` sends that request and prints the status; with `--follow` it prints events for the task until it waits on someone else. Without a task, it asks the scheduler to resume everything and prints the scheduler's state. New `factory scheduler pause|resume|status [--project <p>]`.
- Events `agent-started` and `agent-finished`, and `changed` after every move the runner makes. `GET /logs?follow=true` follows a running session's log.
- On shutdown (SIGTERM, Ctrl-C), stop the agents as Ctrl-C does today, then exit.
- Update `README.md` (`run`, `scheduler`), `docs/how-it-works.md` ("What you type, and what runs") and the `next:` hints the human verbs print, if they still tell the user to type `factory run`. That is a message change the brief allows.
- **Done when:** the three cargo commands pass; scheduler tests with a fake agent command (the core's `test-support` has fakes) cover: a waiting task is started, `max_agents` is respected, pause stops new starts, `run` jumps the queue, a run-locked task is skipped, the paused state survives a restart.

## Step 4: the desktop app as a client

Goal: the front end talks to the server instead of its fake.

- In `apps/desktop/src/api/`: an implementation of the `Factory` interface over `fetch` to `/api/v1`, and live updates from `EventSource` on `/events`. Refusals become the same `RefusalCode`s the fake uses. `current-factory.ts` picks it; the fake stays, chosen with `VITE_FACTORY=fake` for `npm run dev` and for the tests.
- The server's address: a setting in the app (stored in `localStorage`), defaulting to the page's own origin when served by the server, and to `http://127.0.0.1:7777` in the Tauri window.
- The Tauri side: remove `watcher.rs` and the `notify` dependency; allow connecting to the configured server in the content security policy.
- Add `GET /plan` and the logs to the task's detail if the screens have a place for them; if not, leave it and say so.
- **Done when:** `npm run build` and `npm test` pass in `apps/desktop`; `cargo build -p factory-desktop` passes; tests for the HTTP implementation against a stubbed `fetch` cover a list, a refusal with its code, and an event that triggers a reload; by hand, with `factory serve` running, `npm run tauri dev` shows the real board, and a task added with the CLI appears without a reload.

## Step 5: the web UI and the lab

Goal: one binary on the lab serves everything; the phone opens the board.

- `factory-server` embeds `apps/desktop/dist` (with `rust-embed` or similar) behind a cargo feature `web-ui`, off by default, so `cargo build` at the root never needs `npm`. With the feature, `/` serves the front end and unknown non-API paths fall back to `index.html`. Without it, `/` says how to build with the UI.
- `deploy/`: a systemd user unit and a launchd plist for `factory serve --listen 127.0.0.1:7777 --listen <tailnet-ip>:7777`, with a comment on how to get the tailnet address (`tailscale ip -4`).
- A "Running on a server" section in `README.md`: build with the UI, install the unit, set `FACTORY_SERVER` on the laptop, open `http://<lab>:7777` on the phone. What must be logged in on the lab (`claude`, `gh`, git's SSH key).
- The front end works at a phone's width: the board scrolls sideways, the waiting strip is first. Only layout; no new screens.
- **Done when:** `cargo build` at the root passes without `npm`; `cargo build -p factory-server --features web-ui` passes after `npm run build`; a test with the feature serves `index.html` at `/` and at an unknown path, and the API still at `/api/v1`; by hand, the page opens in a browser at the server's address at 390px width without a horizontal scroll on the waiting strip.

## Step 6: desktop notifications

Goal: the desktop tells the user when a task starts waiting on them.

- In the Tauri app, `tauri-plugin-notification`: a system notification on every `waits-on-human` event, naming the project, the task and why (plan to judge, a question, a cap, a plan gap). Clicking it opens the task.
- Not in the browser: the phone's notifications are an open decision in `docs/server.md`; leave them.
- **Done when:** `cargo build -p factory-desktop` and `npm test` pass; a test of the function that turns an event and its task into the notification's text, per reason; by hand, answering a question with the CLI while the app runs gives no notification, and a task that reaches `ready-to-build` gives one.

## Not in scope

- Agent tokens, accounts, HTTPS.
- Phone notifications.
- More than one server in the app.
- A database: the task files stay JSON.
