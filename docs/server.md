# The factory server

The factory runs as a server on one always-on machine and is reached from anywhere: the desktop app, a phone, or a terminal on another computer. The server serves the API, the events and the web UI and runs the agents; the command line, the desktop app and a browser are its clients, and the desktop app notifies. Not built yet: the phone's notifications and agent tokens (see [Security](#security)). How a task moves through it is in [how-it-works.md](how-it-works.md); the app is in [desktop-app.md](desktop-app.md).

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
- **The rules stay in the core.** `factory-core` keeps the transition table, gates and caps; the server calls it.
- **Tailscale is the network.** The server listens on the machine's tailnet address. No port is open to the internet, and Tailscale decides which devices may connect.

## The parts

| Part | Where it runs | What it does |
|---|---|---|
| `factory serve` | the lab | Serves the API, pushes events, runs the agent scheduler, serves the web UI. Owns `~/.factory/` on that machine. |
| `factory <verb>` | anywhere | A thin client: turns the verb into one request, prints the reply, with the same `--json` output as the API. |
| Web UI | a browser, the phone included | The front end of `apps/desktop`, served by the server as a page. |
| Desktop app | a laptop | The same front end in a Tauri window, plus what only a native app can do: system notifications and opening a worktree in an editor. |
| Agents | the lab | `claude -p` in the task's worktree, started by the server. They use the command line (`factory report`, `gate`, `question`, `finding`) against the server on `localhost`: the server starts each one with `FACTORY_SERVER` set to its own address on the machine. |

### Server and client

The same `factory` binary has two roles:

1. **`factory serve`** starts the server. On the lab it runs as a service so it comes back after a reboot: a systemd user unit, see [Running on the lab](#running-on-the-lab).
2. **Every other verb is a client.** It finds the server in `FACTORY_SERVER`, or `server` in `~/.config/factory/client.toml`, and defaults to `http://127.0.0.1:7777`. An address with a name in it (`http://lab:7777`) works only once the server has that name in `allowed_hosts` (see [Security](#security)); an IP address always does. It never starts a server: when nothing answers it fails with the code `server-unreachable`, naming the address, where it came from and how to set it. Before its request it asks the server's version (`GET /version`) and refuses a server that speaks another version of the API (`api-version-mismatch`). It has two users:
   - **Agents.** The phase skills and playbooks speak `factory report`, `factory gate` and so on.
   - **You in a terminal**, on the lab or on a laptop.

A command that names a task in the current directory (no `--project`) works on the lab: the client sends its working directory and the server finds the project. From a laptop the directory means nothing to the server, so `--project` is needed there.

`factory init` registers a repository that is on the server's disk: `factory init` inside it on the lab, or `factory init --repository <absolute path on the lab>` from elsewhere.

`factory serve [--listen <address>]…` listens on `127.0.0.1:7777` unless told otherwise; `--listen` can be repeated, for the tailnet address next to the local one. It refuses `0.0.0.0` and `::` (also written `::ffff:0.0.0.0`) unless `--allow-all-interfaces` is given, for when something in front of it (a firewall) decides what is reachable.

**`factory run` is a client too.** `factory run <task>` asks the server to start that task now and prints the task; with `--follow` it then prints the task's events until its next move is not an agent's. Without a task it resumes the scheduler and prints its state. `factory scheduler status|pause|resume [--project <p>]` shows and pauses the scheduler.

**The server's own address, for its agents,** is the loopback one with the server's port when it listens on loopback or on every interface, and else the first address it listens on.

The server reads `~/.factory/server.toml` when it starts (its keys are in the README's [Configuration](../README.md#configuration)). It stops its agents when it is told to stop (SIGTERM, Ctrl-C, SIGHUP when its terminal goes, SIGQUIT) or ends on a failure of its own: each agent leads a process group of its own, which is asked to end, and whatever is left of it after a few seconds is killed. A server that is killed outright (SIGKILL) cannot do that: its agents go on, and should be stopped by hand before it is started again. A run that is checking a gate when the server stops is left behind after at most 20 seconds, and the server says on its error stream which tasks those were.

## The API

JSON over HTTP, under `/api/v1` (left out below), so the web UI can have `/`. The bodies are the core's views, the same ones `--json` prints, so the command line's JSON output and the API stay one contract. The reference, with every field, query parameter and refusal, is in the specs: [http-api](../openspec/specs/http-api/spec.md), [live-events](../openspec/specs/live-events/spec.md) and [task-attachments](../openspec/specs/task-attachments/spec.md).

`{p}` is the project's name, `{t}` the task's slug; `…` stands for `/projects/{p}/tasks/{t}`.

- `GET /version`: the binary's version and the API's.
- `GET /projects`, `POST /projects` `{repository}`: list the projects, with their readiness; register a repository (`init`).
- `GET /projects/{p}/config`: the project's config.
- `GET /tasks?waiting=true`: the tasks of every project, for the desktop board. The command line no longer lists them: `list --all` adds the recently ended tasks of the project you are in.
- `GET /projects/{p}/tasks`, `POST /projects/{p}/tasks` `{description, slug?}`: list a project's tasks (archived ones left out); add one.
- `GET /projects/{p}/archive`, `GET /projects/{p}/archive/stats`: the tasks closed or cancelled before the last 7 days, searched, filtered, sorted and paged; the last 30 days' totals.
- `GET /projects/{p}/activity?before=&limit=`: the timeline entries of every task of the project, newest first, paged.
- `GET …`, `DELETE …`: a task's status; remove its record.
- `GET …/history`, `GET …/timeline`: its history; its timeline (history, agent sessions, failed runs and gate rounds).
- `GET …/plan`, `POST …/plan`: the files of its plan; start planning it.
- `POST …/{verb}`: `build`, `feedback` `{text}`, `answer` `{answers, decisions, comment}`, `edit` `{description}`, `close`, `report` `{outcome, reason, complexity, complexity_reason, deploy_steps, manual_rollback}`, `advance`, `route` `{route, reason}`, `approve`, `watch`.
- `POST …/cancel` `{force}`: stop its agent, then cancel it (see [Running agents](#running-agents)).
- `POST …/run`: start its agent now, ahead of the queue.
- `GET …/gate`: run its phase's checks.
- `GET …/instructions`: what its agent is told.
- `GET …/questions?open=true`, `POST …/questions`: its questions (only the open ones with `open`); ask one.
- `GET …/findings`, `POST …/findings`, `POST …/findings/fixed` `{ids}`: its findings; record one; mark some fixed.
- `GET …/comments`, `POST …/comments/{comment}`: its pull request's comments with their outcomes; record what was done with one.
- `GET …/logs`: its agent sessions' logs; one with `?name=`; streamed with `?follow=true`, from its last lines with `&tail=N`.
- `POST …/attachments?name=`, `GET …/attachments/{name}`, `DELETE …/attachments/{name}`: attach an image (the raw bytes, up to 10 MiB); read one; remove one from a backlog task.
- `GET /scheduler`: what runs, what waits and why, the pauses, the usage limit wait and the last Claude usage reading.
- `POST /scheduler/pause`, `POST /scheduler/resume` `{project?}`: pause or resume one project or all.
- `POST /scheduler/queue/move` `{project, task, position}`: put a queued task at a place of the whole queue.
- `GET /events`, `GET …/events`: the event stream, of every project or of one task.

A `-` in place of `{p}` or `{t}` means the name is in the query (`?project=`, `?task=`), for names a path cannot carry; `/projects/-/…?directory=<absolute path>` is the project of the directory the caller works in.

**Errors** keep the shape and the codes of `--json`: `{ "error": "<message>", "code": "<code>" }` (see the [README](../README.md#error-codes)). The HTTP status follows the code: `invalid-input` is 400, `origin-not-allowed` and `host-not-allowed` 403, `not-found` and the other `*-not-found` codes 404, `internal` 500, `server-stopping` 503, every other refusal 409; a route asked with a method it does not take is `not-found` with 405. A body over 2 MiB (10 MiB for an image) is `invalid-input`. A failed gate and an `advance` that did not move the task are a 200 with their normal view: the client reads `passed` or `moved`.

**Events** are Server-Sent Events whose data is `{ "project", "task", "kind" }`, `kind` being `changed`, `waits-on-human`, `agent-started`, `agent-finished` or `run-failed`. `task` is null for an event about a project (`init`, a change of its readiness). A listener gets the events from when it connects: it asks the API for the state first. When each is sent is in [live-events](../openspec/specs/live-events/spec.md).

## Running agents

The server runs agents with a scheduler; what it does, seen from the user, is in [how-it-works.md](how-it-works.md#the-scheduler). The details are in the [scheduler](../openspec/specs/scheduler/spec.md) spec. What is particular to the server:

- **Passes.** The scheduler looks for work when the server starts, after every event, when a run ends, after a resume, and at least every `[server] pass_interval_secs` seconds.
- **Concurrency is limited** to `[server] max_agents` (3 by default) agents at work at once. `run` jumps the queue but takes one of those places; it does not add one.
- **The queue can be reordered** from the board's Queue section, by drag and drop or "Move up" / "Move down", or from the whole-queue dialog its "Whole queue" opens (`POST /scheduler/queue/move`). The order, the pauses and the Claude usage limit wait are saved in `~/.factory/scheduler.json`, so a restart keeps them; the last Claude usage reading is saved in `claude-usage.json` next to it.
- **It titles tasks.** After an `add`, and after an `edit` of a backlog task's description, the server asks the title agent, in the background, for a title of a few words: the agent's `[agent] command` (`claude` by default) with `--model sonnet`, no tools, stopped after 120 seconds. It sends `changed` once the title is stored. A title agent that fails leaves the task untitled, shown by its description; the server tries again at its next start.
- **A cancel stops the task's agent first.** `POST …/cancel` stops the session at work on the task (SIGTERM to its process group, then SIGKILL after 5 seconds), waits for it to end, and only then cancels. Every other session is left alone. A cancel refused after its agent was stopped leaves the task with a `problem`, so the scheduler does not start it again behind the human's back.
- **A restart loses no work.** Agents are children of the server, and it stops them when it stops: the work stays in the worktree, the task stays in its phase with nothing counted against it, and the scheduler starts a fresh agent when the server is back.
- **What agents spent** is kept per task as `usage`, by phase; the archive and its stats read it. See [task-usage](../openspec/specs/task-usage/spec.md).
- **Everything is visible through the API:** `GET /scheduler` for what runs and waits, each task's `problem` for why its run did not start or failed.

Where the factory keeps its files on the lab is in [how-it-works.md](how-it-works.md#where-things-are). The laptop keeps nothing of the factory: the command line keeps the server's address (`~/.config/factory/client.toml`), and the app its settings (see [desktop-app.md](desktop-app.md#how-it-fits-the-core)).

## The front ends

The front end talks to the factory through one interface, answered by the server over HTTP and its event stream, or by a fake in memory for work on the screens. It redraws on every event and each time the event stream connects. It makes the human's move and nothing else: after `build` or `answer` the scheduler starts the agent; "Start agent" is the one place it asks for a `run`.

- **The web UI** is the front end served by `factory serve` at `/`, when the binary is built with the `web-ui` feature (see the README's [Install](../README.md#install)). On a phone it is a page, added to the home screen if wanted; nothing to install. A server built without the feature says at `/` how to build one with it.
- **On a narrow screen** the board's sections (Needs you, Running, Pull requests, Queue, Not started, Done today, and Other when a task is in a state the app does not know) stay one under the other and the page scrolls; below 1100px wide the sidebar (Claude usage and Activity) moves under the sections.
- **The desktop app** loads the same front end and adds its settings, system notifications and opening a worktree in VS Code: see [desktop-app.md](desktop-app.md).
- **The plan, the questions and the verification report** come from the API as data: with a remote server there is no worktree on the laptop to open instead.

## Running on the lab

The server runs on the lab as a systemd user service, `deploy/factory.service`, running the `factory` binary built with the web UI and installed in `~/.cargo/bin`. The steps (install, `PATH` and `factory.env`, upgrading) are in the [README](../README.md#running-on-a-server); this section says why it is made this way.

```mermaid
flowchart LR
    subgraph host["The lab, as its user"]
        server["factory serve"] -- starts --> agents["claude -p, git, gh, openspec"]
        agents -- "factory … on 127.0.0.1:7777" --> server
        home["~/.factory"]
        repos["the clones"]
        server --- home
        agents --- repos
    end
    tailnet["tailnet: tailscale ip -4, :7777"] --> server
    local["the lab itself: 127.0.0.1:7777"] --> server
```

- **A user unit, not a system one.** The server and its agents need what the user has: the `claude` login, the `gh` login (git pushes over HTTPS with it, through `gh auth setup-git`, or with the user's SSH keys), the git identity the agents' commits are by, and the toolchains the projects' gates run. A user unit has all of it with nothing copied or mounted, and paths mean the same to the server, the agents and the user. `loginctl enable-linger` starts the user's manager at boot, so the server is there without a login.
- **What is reachable is what it listens on:** `127.0.0.1:7777` and the lab's tailnet address, port 7777, never every interface. The unit asks Tailscale for the address when it starts (`tailscale ip -4`), so nothing names it. A user unit cannot be ordered after `tailscaled.service`, and tailscaled being up is not the address being there: before starting, the unit waits for `tailscale ip -4` to answer, a minute at most; failing that the start fails and systemd tries again (`Restart=on-failure`). If the tailnet address changes, a restart picks it up.
- **The agents' `claude` does not update itself** (`DISABLE_AUTOUPDATER=1`): it changes when the user updates it.
- **It comes back by itself** when it fails and after a reboot. Stopping it (`systemctl --user stop factory`) stops the agents as stopping the server does (see [Server and client](#server-and-client)): SIGTERM goes to the server alone (`KillMode=mixed`), which stops its agents itself; whatever is left after 30 seconds is killed.
- **The name it is reached by.** By the tailnet address everything works as it is. By a MagicDNS name (`http://lab:7777`), the name goes in `allowed_hosts` first (see [Security](#security)).

## Security

- **The server binds to `127.0.0.1` and to the addresses it is given,** on the lab the tailnet address; never to every interface by default. Tailscale ACLs decide which devices reach it. `--allow-all-interfaces` exists for when something in front of the server decides what is reachable; the lab does not use it: it listens on the tailnet address and `127.0.0.1` (see [Running on the lab](#running-on-the-lab)).
- **No accounts.** One user, on their own tailnet.
- **Only known web pages may call the API.** With no accounts, a page of any website the user visits could otherwise send requests to the server from their own browser, which is on the tailnet. Two checks, both made before anything is done:
  1. **The name the server is reached by, on every request** (`Host`), whatever it asks for. It must be an IP address, `localhost`, or a name listed in `allowed_hosts` under `[server]` in `~/.factory/server.toml` (without the port: `lab`, `lab.example.ts.net`). Any other name is refused with `host-not-allowed` (403). This is what stops DNS rebinding: a page that points a name of its own at the server's address would pass for one of the server's own pages, and its requests still carry that name. A request with no `Host` at all is let through; every browser sends one. It also means the command line and the app reach the server by its IP address, or by a name only once that name is in `allowed_hosts`.
  2. **The page a request to the API comes from** (`Origin`, `Sec-Fetch-Site`). Let through:
     - a request with neither header: the command line, an agent, `curl`;
     - the server's own pages: an `Origin` whose host and port are the ones the request was sent to, whatever the scheme (`tailscale serve` speaks HTTPS for it), or no `Origin` with `Sec-Fetch-Site` `same-origin`, `same-site` or `none`;
     - the desktop app's window: `tauri://localhost`, `http://tauri.localhost`, `https://tauri.localhost`;
     - the front end's development server: `http://localhost:1420`, `http://127.0.0.1:1420`;
     - the origins listed in `allowed_origins` under `[server]`, each as `scheme://host[:port]`.

     Refused with `origin-not-allowed` (403): any other `Origin`, reads included, and a request with `Sec-Fetch-Site: cross-site` and no `Origin`, which is what a browser sends for another site's image, script or link (`GET …/gate` runs a project's checks, and a followed log holds a stream). Not sending the CORS headers would not be enough: it stops a page from reading an answer, not from sending a `POST` that needs no preflight.

     The allowed pages are told they may read the answer (`Access-Control-Allow-Origin` with that origin, never `*`), and their preflight is answered (`GET`, `POST`, `DELETE`, with a `content-type`).

  What is not covered: a browser so old that it sends no `Sec-Fetch-Site` can still make another site's plain `GET` reach the API (it cannot read the answer), and any program on a device of the tailnet can call the API, as the command line does.
- **The desktop app may connect to any `http:` or `https:` address** (`connect-src` in its content security policy): the server's address is a setting, so the policy cannot name it. Scripts and pages still come only from the app itself.
- **Agents can call any verb.** Their allowlist has `Bash(factory *)`, so an agent could approve its own plan with `factory build`. Not built yet: the server would give each agent a token scoped to its task and to the agent verbs (`report`, `gate`, `question add`, `finding add`, `status`, `instructions`), and refuse human verbs from it. Until then every client on the tailnet is trusted.
- **HTTPS** through `tailscale serve`, when the phone needs it (web push requires it).

## Open decisions

| Decision | Notes |
|---|---|
| More than one lab | One server per machine is the design. Whether the app shows several servers at once is open. |
