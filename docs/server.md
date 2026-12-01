# The factory server

Design for running the factory on one always-on machine and reaching it from anywhere: the desktop app, a phone, or a terminal on another computer. Being built in the steps of [Order of work](#order-of-work): the server serves the API, the events and the web UI and runs the agents, and the command line, the desktop app and a browser are its clients; the desktop app notifies. The phone's notifications are left. What exists today is in [how-it-works.md](how-it-works.md); the app is in [desktop-app.md](desktop-app.md).

## Why

Before the server, the factory was a command line on the machine you sat at. Every verb was a short-lived process that read and wrote `~/.factory/`, and agents ran only while `factory run` was running in a terminal. That had three limits:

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
| Agents | the lab | `claude -p` in the task's worktree, started by the server. They use the command line (`factory report`, `gate`, `question`, `finding`) against the server on `localhost`: the server starts each one with `FACTORY_SERVER` set to its own address on the machine. |

### What the command line becomes

The same `factory` binary, with two roles:

1. **`factory serve`** starts the server. On the lab it runs as a service so it comes back after a reboot: a container, see [Running on the lab](#running-on-the-lab).
2. **Every other verb is a client.** It finds the server in `FACTORY_SERVER`, or `server` in `~/.config/factory/client.toml`, and defaults to `http://127.0.0.1:7777`. An address with a name in it (`http://lab:7777`) works only once the server has that name in `allowed_hosts` (see [Security](#security)); an IP address always does. It never starts a server: when nothing answers it fails with the code `server-unreachable`, naming the address, where it came from and how to set it. Before its request it asks the server's version (`GET /version`) and refuses a server that speaks another version of the API (`api-version-mismatch`). It has two users:
   - **Agents.** This is why the command line stays: the phase skills and playbooks already speak `factory report`, `factory gate` and so on, and they keep working unchanged.
   - **You in a terminal**, on the lab or on a laptop. Optional once the app covers the human verbs.

A command that names a task in the current directory (no `--project`) still works on the lab: the client sends its working directory and the server finds the project. From a laptop the directory means nothing to the server, so `--project` is needed there.

`factory init` registers a repository that is on the server's disk: `factory init` inside it on the lab, or `factory init --repository <absolute path on the lab>` from elsewhere.

`factory serve [--listen <address>]…` listens on `127.0.0.1:7777` unless told otherwise; `--listen` can be repeated, for the tailnet address next to the local one. It refuses `0.0.0.0` and `::` (also written `::ffff:0.0.0.0`) unless `--allow-all-interfaces` is given, which is for a container, where the outside decides what is published.

**`factory run` is a client too.** It no longer drives agents: `factory run <task>` asks the server to start that task now and prints the task; with `--follow` it then prints the task's events until its next move is not an agent's. Without a task it resumes the scheduler and prints its state. `factory scheduler status|pause|resume [--project <p>]` shows and pauses the scheduler.

**The server's own address, for its agents,** is the loopback one with the server's port when it listens on loopback or on every interface (as in a container), and else the first address it listens on.

The server reads `~/.factory/server.toml` when it starts (`[server] max_agents`, at least 1, and `allowed_origins` and `allowed_hosts`, see [Security](#security)), and stops its agents when it is told to stop (SIGTERM, Ctrl-C, SIGHUP when its terminal goes, SIGQUIT) or ends on a failure of its own: each agent leads a process group of its own, which is asked to end, and whatever is left of it after a few seconds is killed. A server that is killed outright (SIGKILL) cannot do that: its agents go on, and should be stopped by hand before it is started again. The signals are the server's from before its first agent can start. A run that is checking a gate when the server stops is left behind after at most 20 seconds, and the server says on its error stream which tasks those were.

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
| `POST /projects/{p}/tasks/{t}/{verb}` | `plan`, `build`, `feedback` `{text}`, `answer` `{answers, decisions, comment}`, `close`, `cancel` `{force}`, `report` `{outcome, reason}`, `advance` |
| `POST /projects/{p}/tasks/{t}/run` | `run <task>`: starts the task's agent now, ahead of the queue, past `max_agents` and whatever is paused. Answers with the task (as `status`) once the run holds it and has what it needs, before its agent ends. Refused with `no-agent-works` or `blocked` when the next move is not an agent's, `already-running`, `not-ready-to-run` |
| `GET /scheduler` | `scheduler status`: `{ max_agents, paused, paused_projects, running: [{ project, task, log }], queue: [{ project, task, waiting_since, paused, problem }] }`. `log` is the name of the log of the session at work; `problem` is why the task's last run did not start or failed |
| `POST /scheduler/pause`, `POST /scheduler/resume` `{project?}` | `scheduler pause`, `scheduler resume` (and `run` without a task): for the project named, or for every project. Answer with the scheduler's state. A project the factory does not know is `project-not-found` |
| `DELETE /projects/{p}/tasks/{t}` | `remove` |
| `GET /projects/{p}/tasks/{t}/gate` | `gate` |
| `GET`/`POST /projects/{p}/tasks/{t}/questions` | `question list`, `question add` |
| `GET`/`POST /projects/{p}/tasks/{t}/findings`, `POST …/findings/fixed` `{ids}` | `finding list`, `finding add`, `finding fixed` |
| `GET /projects/{p}/tasks/{t}/instructions` | `instructions` |
| `GET /projects/{p}/tasks/{t}/plan` | new: `{ slug, files: [{ path, content }] }`, the files under the task's `plan` path in its worktree, each with its path relative to it. Links are not followed, and a plan path that leads out of the worktree (through `..` or a link) has no files: nothing outside the worktree is read |
| `GET /projects/{p}/tasks/{t}/logs` | new: `{ slug, logs: [{ name, bytes }] }`, the agent sessions' logs; with `?name=<name>`, `{ name, content }` of one. With `?follow=true`, a log as Server-Sent Events: one event per line, whose data is the line, from the log's first line, then an event named `end` once the session that writes it is over (at once for a session that already is). The log is the one named, or else the one of the session at work, or else the newest; a task with no log is `log-not-found` |
| `GET /events` | new: the event stream |
| `GET /projects/{p}/tasks/{t}/events` | new: the event stream of one task |

**The project and the task** are `{p}`, the project's name under `~/.factory/`, and `{t}`, the task's slug. A `-` in the place of either means "not here":

- `/projects/-/…?project=<name>` and `…/tasks/-?task=<slug>` give the name in the query. That is for a name a path cannot carry as it is: the empty one, `.`, `..`, `-` itself, or one with anything but letters, digits, `-`, `_` and `.`. The server then gets what was typed and refuses it as the core does (`project-not-found`, the slug's `invalid-input`), whatever the verb. The command line sends every such name this way.
- `/projects/-/…?directory=<path>`, with no `?project=`, is the project of the directory the caller works in, as the command line finds it in a repository. Only the absence of a name means "no project": a project called `-` is `?project=-`.

A name in the path wins over the query. `directory` is an absolute path on the server's machine; a relative one is refused (`invalid-input`), and so is the `repository` of `POST /projects`. `GET /tasks` is `list --all`: `?project=` is refused there, as `--all` with `--project` is.

**Errors** keep the shape and the codes of today's `--json`: `{ "error": "<message>", "code": "<code>" }` (see the error codes in the [README](../README.md#error-codes)). The HTTP status follows the code: `not-found` and the other `*-not-found` codes are 404, `internal` is 500, `invalid-input` is 400, `origin-not-allowed` and `host-not-allowed` are 403 (a web page that may not call the server, and a name the server does not answer to, see [Security](#security); both are refused before the route is looked at), every other refusal is 409. Every answer of the API's router that is not a success has that shape, also what never reaches the core: a request it cannot read (a body that is not the JSON expected or is over 2 MB, a query, a name in the path that is not UTF-8) is `invalid-input`, 400; a route it does not have, or a verb of a task it does not know, is `not-found`, 404; a route asked with a method it does not take is `not-found` too, with status 405, the one status that does not follow from the code. The one exception is below the router: the HTTP layer refuses a malformed request, or a request line over about 64 KB, with a bare status and no body (400, 414), which the command line reports as `internal`. A failed gate and an `advance` that did not move the task are a 200 with their normal view and nothing added, as they exit 1 today with no code: the client reads `passed` in the gate's view and `moved` in the advance's, prints the view and exits 1 when it is false.

**Events** are Server-Sent Events whose data is `{ "project", "task", "kind" }`, where `kind` is `changed`, `waits-on-human`, `agent-started` or `agent-finished`. `changed` is sent after each command that succeeded, and `waits-on-human` after it when the command made the task's next move a human's; a task that is added waiting on a human only gets `changed`. `waits-on-human` is sent once for each time a task's next move becomes a human's, whoever made it so: when an agent leaves its own task to a human (`report … needs-human`), the command says it and the end of the session does not say it again. `task` is null for `init`. A run of the scheduler sends `changed` then `agent-started` when it starts an agent's session (starting it is recorded on the task), and when the session's phase ends `agent-finished`, `changed` and, if the task is now a human's and no command said so already, `waits-on-human`. A run that fails sends `agent-finished` if a session was at work, then `changed`. Pausing and resuming the scheduler send no event. A listener gets the events from when it connects: it asks the API for the state first. They replaced the desktop app's file watcher: the server is the only writer, so it knows every change as it makes it, and it never has to watch a folder.

## Running agents

The server replaces `factory run` in a terminal with a scheduler.

- **It picks up work by itself.** When the server starts and after every event, every task whose next move is an agent's (`waits_on = agent`) and that no agent runs is started. A human verb needs no `factory run` after it: `build` or `answer` is enough, and the scheduler starts the agent. This is iteration 5 of the [roadmap](roadmap.md).
- **Concurrency is limited.** `[server] max_agents` in `~/.factory/server.toml`, 3 by default. Tasks wait in the order they started waiting: the one whose last change is oldest goes first.
- **It can be paused,** for one project or for all of them, so the lab stops spending tokens without cancelling anything. An agent at work finishes its phase; the task's next phase waits. Once the pause is answered no agent starts for what is paused. The pauses are kept in `~/.factory/scheduler.json`, next to `server.toml`, so a restart does not forget them. Resuming everything also resumes the projects paused by name.
- **Each run is the same as before the server:** preflight, run lock, a fresh `claude -p` per phase, the gate after it. The code is `TaskRunner`, called from a thread of the server instead of from the command line.
- **`run` stays as a request** to start a task now: ahead of the queue, past `max_agents`, and whatever is paused. A task started this way is driven through its phases even while the scheduler is paused.
- **A task that cannot start does not stop the others.** One whose preflight fails, or whose run ends in an error, stays in the queue with why (`problem` in `GET /scheduler`). The scheduler leaves it alone until the task changes, or until `run` or `resume` asks again, so a broken task is not retried on every event. If the tasks themselves cannot be read, the scheduler starts nothing and says why on the server's error stream; `GET /scheduler` then fails with the same reason.
- **A restart loses no work.** Agents are children of the server, and it stops them when it stops: the work stays in the worktree, the task stays in its phase with nothing counted against it, and the scheduler starts a fresh agent when the server is back.

## Where things live

Everything is on the lab:

- `~/.factory/` exactly as today: configs, task records, questions, findings, logs, locks, playbooks.
- The repositories the factory is set up for, and their worktrees.
- The credentials agents and gates use: the `claude` login and the `gh` login, which git pushes with too. In the container they are two tokens (see [Running on the lab](#running-on-the-lab)).

The task files stay JSON. With one writer, a database is not needed to stay consistent; moving to SQLite later is an option, not a requirement.

The laptop keeps nothing of the factory: the command line keeps the server's address (`~/.config/factory/client.toml`), and the app keeps its two settings, the server's address and the SSH host of the server's machine.

## The front ends

The front end talks to the factory through one interface, `Factory` in `apps/desktop/src/api/factory.ts`. The server answers it over `fetch` and `EventSource` (`http-factory.ts`, `server-events.ts`); a fake in memory still does for work on the screens (`VITE_FACTORY=fake`). The front end redraws on every event and each time the event stream connects, since it did not hear what happened before.

The front end makes the human's move and nothing else: after `plan`, `build`, `feedback` or `answer` it does not ask for a `run`, the scheduler starts the agent. Its "Start agent" is the one place it asks for a `run`.

- **The web UI** is the front end built with Vite and served by `factory serve` at `/`. On a phone it is a page, added to the home screen if wanted. Nothing to install. The build (`apps/desktop/dist`) is embedded in the binary by the cargo feature `web-ui`, which is off by default so that `cargo build` never needs `npm`:

  ```bash
  (cd apps/desktop && npm ci && npm run build)
  cargo build --release --locked -p factory-cli --features web-ui
  ```

  With the feature and no build of the front end, the cargo build fails saying to run `npm run build`. The server answers every `GET` outside `/api` with the build's file of that name, or else with the front end's page (`index.html`), which draws every screen; a file that is missing is a `not-found`, and a file is whatever is under `/assets/` or has an extension (`/favicon.ico`), so only a path without one gets the page. The page is revalidated on each visit (`Cache-Control: no-cache`) and the files under `assets/`, which Vite names after their content, are kept for good. Whatever is under `/api` is the API's, however the path is written (`//api/…`): a route it does not have is refused as JSON there, never answered with the page. A server built without the feature says at `/` how to build one with it, and has nothing else outside the API. The name the server is reached by is checked for the pages as for the API (see [Security](#security)).
- **On a phone** (600px wide or less) the board is one page that scrolls down: what waits on you comes first, one task under the other, with nothing to scroll sideways; the columns of the phases come after and scroll sideways. A task's screen puts the plan first and the move under it.
- **The desktop app** loads the same front end and adds:
  - a setting for the server's address, kept in the window's `localStorage`. Without one the app talks to `http://127.0.0.1:7777`; the web UI talks to the server that served it;
  - a system notification each time a task starts waiting on you: one for each `waits-on-human` event, naming the project, the task and why. Clicking it opens the task. A page in a browser asks for nothing and shows nothing. See [desktop-app.md](desktop-app.md#notifications);
  - "open the worktree": a setting names the lab's SSH host, and the app opens VS Code over SSH there (`vscode://vscode-remote/ssh-remote+<host><path>`). With no host set it opens the path on this machine (`vscode://file<path>`), which is right when the server runs here.
- **The plan, the questions and the verification report** come from the API as data. That was needed anyway (S6, S7 in [desktop-app.md](desktop-app.md)); with a remote server there is no worktree on the laptop to open instead.

## Running on the lab

The server runs on the lab in a container, started by Docker Compose from `deploy/`. One image holds what a task needs: the `factory` binary with the web UI, `git`, `gh`, `claude` and `openspec`. The steps are in the [README](../README.md#running-on-a-server).

```mermaid
flowchart LR
    subgraph host["The lab"]
        subgraph container["container: factory serve, 0.0.0.0:7777"]
            server["factory serve"] -- starts --> agents["claude -p, git, gh, openspec"]
            agents -- "factory … on 127.0.0.1:7777" --> server
        end
        home["FACTORY_HOME"]
        repos["REPOS_DIR"]
        container -- "same path" --- home
        container -- "same path" --- repos
    end
    tailnet["tailnet: TAILNET_IP:7777"] --> container
    local["the lab itself: 127.0.0.1:7777"] --> container
```

- **The image** (`deploy/Dockerfile`, built from the repository's root) is made in three stages: the front end with `npm`, the binary with `cargo build --release --locked -p factory-cli --features web-ui`, and what runs: Node (which `claude` and `openspec` need), `git`, `gh`, `claude`, `openspec` (at the versions named in `.env`, `CLAUDE_CODE_VERSION` and `OPENSPEC_VERSION`, so that a rebuild does not change the agents' tools by itself) and `factory` in `/usr/local/bin`, on the `PATH` of the server and of the agents it starts. It starts `factory serve --listen 0.0.0.0:7777 --allow-all-interfaces`, so the agents' `FACTORY_SERVER` is `http://127.0.0.1:7777`, inside the container.
- **What is reachable is what is published.** The server listens on every interface of the container; Compose publishes the port on the lab's tailnet address (`TAILNET_IP`) and on `127.0.0.1`, and nowhere else. Tailscale runs on the lab, not in the container, and has to have its address before Docker starts the container: Docker cannot publish on an address the lab does not have yet, and does not try again a container it could not start. So after a reboot the server is back only if Docker starts after Tailscale: with systemd, a drop-in for `docker.service` that orders it after `tailscaled.service` and waits for `tailscale ip -4` to answer (the lines are in the [README](../README.md#running-on-a-server)); failing that, `docker compose up -d` starts it. Compose refuses to start with `TAILNET_IP`, or any other variable it needs, missing or empty, rather than publish on every interface.
- **State and repositories are folders of the lab,** mounted at the same paths inside the container: `FACTORY_HOME` (projects, tasks, worktrees, playbooks, `server.toml`) and `REPOS_DIR` (the clones). The same paths, because the factory records absolute paths (a project's repository, a task's worktree) and so does git for its worktrees: they mean the same on the lab and in the container, and `factory init --repository` takes the path the repository has on the lab. A project whose `worktrees_dir` is outside these two folders cannot work. Playbooks are copied into `FACTORY_HOME/playbooks`: a link to a file outside the two folders leads nowhere in the container.
- **It does not run as root.** The image has one user, `factory`, with the ids given when it is built (`FACTORY_UID`, `FACTORY_GID` in `.env`; 1000 by default): the ids of the lab's user who owns the two folders, so that the server can write them and what it writes is that user's. Changing them means building the image again. Where the ids still differ, git would refuse the repositories as someone else's: the container trusts every directory (`safe.directory = *`), since all it holds are the folders it was given.
- **Credentials come from `deploy/.env`,** which git ignores (`.env.example` is the template): `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`) for the agents, and `GH_TOKEN` for `gh` and, through `gh auth setup-git`, which runs when the container starts, for git over HTTPS. So the repositories are cloned with their `https://` address: there are no SSH keys in the container. `GIT_USER_NAME` and `GIT_USER_EMAIL` are who the agents' commits are by; Compose requires them, since without them git refuses a commit in the middle of a task. Nothing else of the user's is in the container: whatever the agents keep in their home is gone with the container.
- **It comes back by itself** when it fails and, with Docker ordered after Tailscale as above, after a reboot: `restart: unless-stopped`. Stopping it stops the agents as stopping the server does (see [What the command line becomes](#what-the-command-line-becomes)); Compose waits 30 seconds for that, and the container has an init process, which reaps what the agents leave behind.
- **A project that needs more** than the image has (a toolchain for its gates, a database client) builds its own image on top of it and names it in `.env` (`FACTORY_IMAGE`). `deploy/Dockerfile.rust` is the example: the base plus the Rust toolchain.
- **The name it is reached by.** By the tailnet address everything works as it is. By a MagicDNS name (`http://lab:7777`), the name goes in `allowed_hosts` in `FACTORY_HOME/server.toml` first (see [Security](#security)).

## Security

- **The server binds to `127.0.0.1` and to the addresses it is given,** on the lab the tailnet address; never to every interface by default. Tailscale ACLs decide which devices reach it. `--allow-all-interfaces` exists for a container, where the ports that are published decide what is reachable: on the lab, the tailnet address and `127.0.0.1` (see [Running on the lab](#running-on-the-lab)).
- **No accounts in the first version.** One user, on their own tailnet.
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
- **Agents can call any verb.** Their allowlist has `Bash(factory *)`, so an agent could approve its own plan with `factory build`. That is true today too; with a server it can be closed: the server gives each agent a token scoped to its task and to the agent verbs (`report`, `gate`, `question add`, `finding add`, `status`, `instructions`), and refuses human verbs from it.
- **HTTPS** through `tailscale serve`, when the phone needs it (web push requires it).

## Order of work

Each step is usable on its own.

1. **One API in the core.** Done. A `Command` per verb that changes state and a `Query` per verb that reads, returning views and the coded errors (`factory_core::api`). Each is sent with a project selector: the caller's directory and, optionally, a project's name. The command line calls it in-process. A refactor: no behaviour changes. `run` is not part of it: it is a request to the server's scheduler (step 3).
2. **`factory serve`, without agents.** Done. A `factory-server` crate serving that API and the event stream, with the plan and the logs of a task as data. The command line is a client over HTTP; its tests call the API in-process, behind the same trait.
3. **The scheduler.** Done. The server runs agents; `factory run` is a request. Concurrency and pause.
4. **The app as a client.** Done. The `Factory` implementation over HTTP and the event stream; the file watcher is gone. The server answers the app's window across origins (see [Security](#security)). The human verbs, the plan and the agents' logs come from the API.
5. **The web UI and the lab.** Done. The server serves the front end (the `web-ui` feature); it runs on the lab in a container (`deploy/`), reached over Tailscale from the laptop and the phone. See [Running on the lab](#running-on-the-lab).
6. **Notifications.** Done on the desktop, from the event stream (`tauri-plugin-notification`). The phone is left: web push, or a push service such as ntfy (see [Open decisions](#open-decisions)).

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
