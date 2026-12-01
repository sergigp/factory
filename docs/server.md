# The factory server

Design for running the factory on one always-on machine and reaching it from anywhere: the desktop app, a phone, or a terminal on another computer. Being built in the steps of [Order of work](#order-of-work): the server serves the API and the events, and the command line is its client; it does not run agents yet, so `factory run` still does, in the terminal. What exists today is in [how-it-works.md](how-it-works.md); the app is in [desktop-app.md](desktop-app.md).

## Why

Today the factory is a command line on the machine you sit at. Every verb is a short-lived process that reads and writes `~/.factory/`, and agents run only while `factory run` is running in a terminal. That has three limits:

- **Agents stop when the laptop does.** Closing the lid or the terminal kills a phase halfway.
- **State lives where you typed.** The desktop app has to run on the same machine, because it reads `~/.factory/` and calls the local binary.
- **Nothing can be seen from a phone.** There is nothing to connect to.

The goal: the factory runs on a home lab machine that is always on. It holds the state, the repositories, the worktrees and the agents. Every screen is a client.

## The shape

```mermaid
flowchart LR
    subgraph lab["Home lab (always on)"]
        server["factory serve<br/>HTTP API + events + web UI"]
        core["factory-core<br/>rules, gates, caps"]
        store["~/.factory<br/>tasks, history, logs"]
        repos["repositories + worktrees"]
        agents["claude -p<br/>one per phase"]
        acli["factory report / gate / question<br/>(agents' CLI)"]
        server --> core --> store
        core --> repos
        server -- starts --> agents
        agents --> acli -- localhost --> server
    end
    desktop["Desktop app<br/>(Tauri)"]
    phone["Phone browser"]
    cli["factory CLI<br/>on a laptop"]
    desktop -- HTTP over Tailscale --> server
    phone -- HTTP over Tailscale --> server
    cli -- HTTP over Tailscale --> server
```

- **One server per machine:** `factory serve`. It is the only process that changes factory state and the only one that starts agents.
- **Every front end is a client of its HTTP API.** The desktop app, the phone and the command line all send the same requests. None of them reads `~/.factory/` or calls the binary.
- **The rules do not move.** `factory-core` keeps the transition table, gates and caps. The server calls it the way the command line does today.
- **Tailscale is the network.** The server listens on the machine's tailnet address. No port is open to the internet, and Tailscale decides which devices may connect.

## The parts

| Part | Where it runs | What it does |
|---|---|---|
| `factory serve` | the lab | Serves the API, pushes events, runs the agent scheduler, serves the web UI. Owns `~/.factory/` on that machine. |
| `factory <verb>` | anywhere | A thin client: turns the verb into one request, prints the reply. Same verbs, flags and `--json` output as today. |
| Web UI | a browser, the phone included | The React front end of `apps/desktop`, served by the server as a page. |
| Desktop app | a laptop | The same front end in a Tauri window, plus what only a native app can do: system notifications, a menu bar item, opening a worktree in an editor. |
| Agents | the lab | `claude -p` in the task's worktree, started by the server. They use the command line (`factory report`, `gate`, `question`, `finding`) against the server on `localhost`. |

### What the command line becomes

The same `factory` binary, with two roles:

1. **`factory serve`** starts the server. On the lab it runs as a service (systemd or launchd) so it comes back after a reboot.
2. **Every other verb is a client.** It finds the server in `FACTORY_SERVER`, or `server` in `~/.config/factory/client.toml`, and defaults to `http://127.0.0.1:7777`. It never starts a server: when nothing answers it fails with the code `server-unreachable`, naming the address, where it came from and how to set it. Before its request it asks the server's version (`GET /version`) and refuses a server that speaks another version of the API (`api-version-mismatch`). It has two users:
   - **Agents.** This is why the command line stays: the phase skills and playbooks already speak `factory report`, `factory gate` and so on, and they keep working unchanged.
   - **You in a terminal**, on the lab or on a laptop. Optional once the app covers the human verbs.

A command that names a task in the current directory (no `--project`) still works on the lab: the client sends its working directory and the server finds the project. From a laptop the directory means nothing to the server, so `--project` is needed there.

`factory init` registers a repository that is on the server's disk: `factory init` inside it on the lab, or `factory init --repository <absolute path on the lab>` from elsewhere.

`factory serve [--listen <address>]…` listens on `127.0.0.1:7777` unless told otherwise; `--listen` can be repeated, for the tailnet address next to the local one. It refuses `0.0.0.0` and `::` (also written `::ffff:0.0.0.0`) unless `--allow-all-interfaces` is given, which is for a container, where the outside decides what is published.

**For now `factory run` is not a client.** It drives the agents in the process you start it in, on the machine that holds `~/.factory/`, as before the server, and does not look for the server's address. The agents it starts call `factory report` and the like, which are clients: a `factory serve` over the same `~/.factory/` must be running on that machine. Step 3 moves the agents into the server.

## The API

JSON over HTTP, under `/api/v1` (left out of the table), so the web UI can have `/`. The bodies are the core's views (`views/`), the same ones `--json` prints today, so the command line's JSON output and the API stay one contract.

| Request | Verb today |
|---|---|
| `GET /version` | new: `{ version, api_version }`, the binary's version and the API's (1) |
| `GET /projects` | `projects` |
| `POST /projects` `{repository}` | `init` |
| `GET /projects/{p}/config` | `config` |
| `GET /tasks?waiting=true` | `list --all [--waiting]` |
| `GET /projects/{p}/tasks` | `list` |
| `POST /projects/{p}/tasks` `{description, slug?}` | `add` |
| `GET /projects/{p}/tasks/{t}` | `status` |
| `GET /projects/{p}/tasks/{t}/history` | `history` |
| `POST /projects/{p}/tasks/{t}/{verb}` | `plan`, `build`, `feedback` `{text}`, `answer` `{answers, decisions, comment}`, `close`, `cancel` `{force}`, `report` `{outcome, reason}`, `advance`; `run` in step 3 |
| `DELETE /projects/{p}/tasks/{t}` | `remove` |
| `GET /projects/{p}/tasks/{t}/gate` | `gate` |
| `GET`/`POST /projects/{p}/tasks/{t}/questions` | `question list`, `question add` |
| `GET`/`POST /projects/{p}/tasks/{t}/findings`, `POST …/findings/fixed` `{ids}` | `finding list`, `finding add`, `finding fixed` |
| `GET /projects/{p}/tasks/{t}/instructions` | `instructions` |
| `GET /projects/{p}/tasks/{t}/plan` | new: `{ slug, files: [{ path, content }] }`, the files under the task's `plan` path in its worktree, each with its path relative to it. Links are not followed, and a plan path that leads out of the worktree (through `..` or a link) has no files: nothing outside the worktree is read |
| `GET /projects/{p}/tasks/{t}/logs` | new: `{ slug, logs: [{ name, bytes }] }`, the agent sessions' logs; with `?name=<name>`, `{ name, content }` of one. Following a log live (`?follow=true`) comes in step 3 |
| `GET /events` | new: the event stream |

**The project and the task** are `{p}`, the project's name under `~/.factory/`, and `{t}`, the task's slug. A `-` in the place of either means "not here":

- `/projects/-/…?project=<name>` and `…/tasks/-?task=<slug>` give the name in the query. That is for a name a path cannot carry as it is: the empty one, `.`, `..`, `-` itself, or one with anything but letters, digits, `-`, `_` and `.`. The server then gets what was typed and refuses it as the core does (`project-not-found`, the slug's `invalid-input`), whatever the verb. The command line sends every such name this way.
- `/projects/-/…?directory=<path>`, with no `?project=`, is the project of the directory the caller works in, as the command line finds it in a repository. Only the absence of a name means "no project": a project called `-` is `?project=-`.

A name in the path wins over the query. `directory` is an absolute path on the server's machine; a relative one is refused (`invalid-input`), and so is the `repository` of `POST /projects`. `GET /tasks` is `list --all`: `?project=` is refused there, as `--all` with `--project` is.

**Errors** keep the shape and the codes of today's `--json`: `{ "error": "<message>", "code": "<code>" }` (see the error codes in the [README](../README.md#error-codes)). The HTTP status follows the code: `not-found` and the other `*-not-found` codes are 404, `internal` is 500, `invalid-input` is 400, every other refusal is 409. Every answer of the API's router that is not a success has that shape, also what never reaches the core: a request it cannot read (a body that is not the JSON expected or is over 2 MB, a query, a name in the path that is not UTF-8) is `invalid-input`, 400; a route it does not have, or a verb of a task it does not know, is `not-found`, 404; a route asked with a method it does not take is `not-found` too, with status 405, the one status that does not follow from the code. The one exception is below the router: the HTTP layer refuses a malformed request, or a request line over about 64 KB, with a bare status and no body (400, 414), which the command line reports as `internal`. A failed gate and an `advance` that did not move the task are a 200 with their normal view and nothing added, as they exit 1 today with no code: the client reads `passed` in the gate's view and `moved` in the advance's, prints the view and exits 1 when it is false.

**Events** are Server-Sent Events whose data is `{ "project", "task", "kind" }`, where `kind` is `changed`, `waits-on-human`, `agent-started` or `agent-finished` (the last two come with the scheduler, in step 3). `changed` is sent after each command that succeeded, and `waits-on-human` after it when the command made the task's next move a human's; a task that is added waiting on a human only gets `changed`. `task` is null for `init`. A listener gets the events from when it connects: it asks the API for the state first. They replace the desktop app's file watcher: the server is the only writer, so it knows every change as it makes it, and it never has to watch a folder.

## Running agents

The server replaces `factory run` in a terminal with a scheduler.

- **It picks up work by itself.** Every task whose next move is an agent's (`waits_on = agent`) is started, as `factory run` with no task does today. A human verb no longer needs a `factory run` after it: `build` or `answer` is enough, and the scheduler starts the agent. This is iteration 5 of the [roadmap](roadmap.md).
- **Concurrency is limited.** `[server] max_agents` in the server's config, 2 by default. Tasks wait in the order they started waiting.
- **It can be paused,** for one project or for all of them, so the lab stops spending tokens without cancelling anything.
- **Each run is the same as today:** preflight, run lock, a fresh `claude -p` per phase, the gate after it. The code is `TaskRunner`, called from a worker instead of from the command line.
- **`run` stays as a request** to start a task now, ahead of the queue, or after a pause.
- **A restart loses no work.** Agents are children of the server, so if it stops they stop, as with Ctrl-C today: the work stays in the worktree, the task stays in its phase, and the scheduler starts a fresh agent when the server is back.

## Where things live

Everything is on the lab:

- `~/.factory/` exactly as today: configs, task records, questions, findings, logs, locks, playbooks.
- The repositories the factory is set up for, and their worktrees.
- The credentials agents and gates use: `claude` login, `gh` login, SSH keys for `git push`.

The task files stay JSON. With one writer, a database is not needed to stay consistent; moving to SQLite later is an option, not a requirement.

The laptop keeps nothing except the client's server address.

## The front ends

The desktop app already talks to the factory through one interface, `Factory` in `apps/desktop/src/api/factory.ts`, answered today by a fake in memory. The server adds a second implementation over `fetch` and `EventSource`. No screen changes.

- **The web UI** is the front end built with Vite and served by `factory serve` at `/`. On a phone it is a page, added to the home screen if wanted. Nothing to install.
- **The desktop app** loads the same front end and adds:
  - a setting for the server's address;
  - system notifications when a task starts waiting on you (from the `waits-on-human` event);
  - "open the worktree": on another machine it opens the editor over SSH to the lab (for example VS Code's `vscode://vscode-remote/ssh-remote+<host><path>`), not a local path.
- **The plan, the questions and the verification report** come from the API as data. That was needed anyway (S6, S7 in [desktop-app.md](desktop-app.md)); with a remote server there is no worktree on the laptop to open instead.

## Security

- **The server binds to `127.0.0.1` and to the addresses it is given,** on the lab the tailnet address; never to every interface by default. Tailscale ACLs decide which devices reach it. `--allow-all-interfaces` exists for a container, where the ports that are published decide what is reachable.
- **No accounts in the first version.** One user, on their own tailnet.
- **Agents can call any verb.** Their allowlist has `Bash(factory *)`, so an agent could approve its own plan with `factory build`. That is true today too; with a server it can be closed: the server gives each agent a token scoped to its task and to the agent verbs (`report`, `gate`, `question add`, `finding add`, `status`, `instructions`), and refuses human verbs from it.
- **HTTPS** through `tailscale serve`, when the phone needs it (web push requires it).

## Order of work

Each step is usable on its own.

1. **One API in the core.** Done. A `Command` per verb that changes state and a `Query` per verb that reads, returning views and the coded errors (`factory_core::api`). Each is sent with a project selector: the caller's directory and, optionally, a project's name. The command line calls it in-process. A refactor: no behaviour changes. `run` is not part of it: it joins in step 3.
2. **`factory serve`, without agents.** Done. A `factory-server` crate serving that API and the event stream, with the plan and the logs of a task as data. The command line is a client over HTTP; its tests call the API in-process, behind the same trait. `factory run` is the exception: it stays in-process until step 3.
3. **The scheduler.** The server runs agents; `factory run` becomes a request. Concurrency and pause.
4. **The app as a client.** The `Factory` implementation over HTTP; the file watcher goes. Build the human verbs (step 4 of the app) here, not over the binary.
5. **The web UI and the lab.** The server serves the front end; run it as a service on the lab, reach it over Tailscale from the laptop and the phone.
6. **Notifications.** Desktop first, from the event stream. Phone after: web push, or a push service such as ntfy.

## What does not change

- The phases, transitions, gates, round caps and outcomes.
- The task files and the layout of `~/.factory/`.
- The phase skills and the playbooks: agents keep calling `factory`.
- The verbs, their flags and their `--json` output.

## Decided

| Decision | Choice |
|---|---|
| A server always, or the command line in-process when no server runs | Always: one writer, one code path. The command line never starts a server: when nothing answers it fails with `server-unreachable` and says how to start one or name another. Tests keep an in-process transport. |
| HTTP stack | `axum` on `tokio` for the server, a blocking client (`ureq`) for the command line. |
| Agent tokens | Later. The first version trusts every client on the tailnet. |
| The web UI | Built by Vite and embedded in the binary behind a cargo feature (`web-ui`), so building the core and the command line never needs `npm`. |

## Open decisions

| Decision | Notes |
|---|---|
| Phone notifications | Web push through `tailscale serve`, or a push service. |
| More than one lab | One server per machine is the design. Whether the app shows several servers at once is open. |
| Logs | Streamed whole, or only their tail. Sessions can be long. |
