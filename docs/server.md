# The factory server

The factory runs as a server on one always-on machine and is reached from anywhere: the desktop app, a phone, or a terminal on another computer. The server serves the API, the events and the web UI and runs the agents; the command line, the desktop app and a browser are its clients, and the desktop app notifies. Not built yet: the phone's notifications and agent tokens (see [Security](#security)). How a task moves through it is in [how-it-works.md](how-it-works.md); the app is in [desktop-app.md](desktop-app.md).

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
| Desktop app | a laptop | The same front end in a Tauri window, plus what only a native app can do: system notifications and opening a worktree in an editor. |
| Agents | the lab | `claude -p` in the task's worktree, started by the server. They use the command line (`factory report`, `gate`, `question`, `finding`) against the server on `localhost`: the server starts each one with `FACTORY_SERVER` set to its own address on the machine. |

### What the command line becomes

The same `factory` binary, with two roles:

1. **`factory serve`** starts the server. On the lab it runs as a service so it comes back after a reboot: a systemd user unit, see [Running on the lab](#running-on-the-lab).
2. **Every other verb is a client.** It finds the server in `FACTORY_SERVER`, or `server` in `~/.config/factory/client.toml`, and defaults to `http://127.0.0.1:7777`. An address with a name in it (`http://lab:7777`) works only once the server has that name in `allowed_hosts` (see [Security](#security)); an IP address always does. It never starts a server: when nothing answers it fails with the code `server-unreachable`, naming the address, where it came from and how to set it. Before its request it asks the server's version (`GET /version`) and refuses a server that speaks another version of the API (`api-version-mismatch`). It has two users:
   - **Agents.** This is why the command line stays: the phase skills and playbooks already speak `factory report`, `factory gate` and so on, and they keep working unchanged.
   - **You in a terminal**, on the lab or on a laptop. Optional once the app covers the human verbs.

A command that names a task in the current directory (no `--project`) still works on the lab: the client sends its working directory and the server finds the project. From a laptop the directory means nothing to the server, so `--project` is needed there.

`factory init` registers a repository that is on the server's disk: `factory init` inside it on the lab, or `factory init --repository <absolute path on the lab>` from elsewhere.

`factory serve [--listen <address>]…` listens on `127.0.0.1:7777` unless told otherwise; `--listen` can be repeated, for the tailnet address next to the local one. It refuses `0.0.0.0` and `::` (also written `::ffff:0.0.0.0`) unless `--allow-all-interfaces` is given, for when something in front of it (a firewall) decides what is reachable.

**`factory run` is a client too.** It no longer drives agents: `factory run <task>` asks the server to start that task now and prints the task; with `--follow` it then prints the task's events until its next move is not an agent's. Without a task it resumes the scheduler and prints its state. `factory scheduler status|pause|resume [--project <p>]` shows and pauses the scheduler.

**The server's own address, for its agents,** is the loopback one with the server's port when it listens on loopback or on every interface, and else the first address it listens on.

The server reads `~/.factory/server.toml` when it starts (`[server] max_agents`, at least 1, `pass_interval_secs`, the most seconds between two passes of the scheduler over the queue, 10 by default, from 1 to 3600, and `allowed_origins` and `allowed_hosts`, see [Security](#security)), and stops its agents when it is told to stop (SIGTERM, Ctrl-C, SIGHUP when its terminal goes, SIGQUIT) or ends on a failure of its own: each agent leads a process group of its own, which is asked to end, and whatever is left of it after a few seconds is killed. A server that is killed outright (SIGKILL) cannot do that: its agents go on, and should be stopped by hand before it is started again. The signals are the server's from before its first agent can start. A run that is checking a gate when the server stops is left behind after at most 20 seconds, and the server says on its error stream which tasks those were.

## The API

JSON over HTTP, under `/api/v1` (left out of the table), so the web UI can have `/`. The bodies are the core's views (`views/`), the same ones `--json` prints today, so the command line's JSON output and the API stay one contract.

| Request | Verb today |
|---|---|
| `GET /version` | new: `{ version, api_version }`, the binary's version and the API's (1) |
| `GET /projects` | `projects` |
| `POST /projects` `{repository}` | `init` |
| `GET /projects/{p}/config` | `config` |
| `GET /tasks?waiting=true` | `list --all [--waiting]` |
| `GET /projects/{p}/tasks` | `list`; an archived task (closed or cancelled before today, the server's local day) is left out, as it is of `GET /tasks`. `GET /projects/{p}/tasks/{t}` still answers it, with `archived` true; every task view has `archived` |
| `GET /projects/{p}/archive?search=&outcome=&sort=&offset=&limit=` | `list --archived`: `{ tasks, counts, more }`, the archived tasks, each `{ slug, number, title, description, outcome, pull_request_url, closed_at, cost_usd, agent_seconds }` (what its agents spent in dollars and how long they worked) with `outcome` `merged`, `closed` (pull request closed without a merge) or `cancelled`. `search` keeps tasks whose title or description holds it (case-insensitive); `outcome` keeps one outcome; `sort` is `newest` (newest closed first, the default), `cost` (most expensive first) or `longest` (most agent time first); `counts` `{ all, merged, closed, cancelled }` follow the search only; `limit` is 1 to 200 (50 when not given); an unknown `outcome` or `sort`, a `limit` out of range and an `offset` or `limit` that is not a whole number are `invalid-input` |
| `GET /projects/{p}/archive/stats` | new: `{ tasks_merged, spent_usd, median_agent_seconds, median_cost_usd, cost_by_phase: { planning, building, verification, publishing, review } }` over the tasks closed or cancelled in the last 30 local days, today included, cancelled ones too, each with its whole cost; money in dollars; the medians are null with no such task |
| `POST /projects/{p}/tasks` `{description, slug?}` | `add` |
| `GET /projects/{p}/tasks/{t}` | `status` |
| `GET /projects/{p}/tasks/{t}/history` | `history` |
| `GET /projects/{p}/activity?before=<RFC 3339>&limit=<n>` | `{ entries }`: the timeline entries of every task of the project, closed and cancelled ones included, newest first, each `{ task, title, entry }` with `entry` as in `…/timeline` (a session has no `usage` here: no log is read). Questions asked and answered are the `needs-human` and `answered` history entries. `limit` is 1 to 200 (50 when not given), `before` is exclusive, to page; a `limit` out of range, a `before` that is not an RFC 3339 time and a `limit` that is not a whole number are `invalid-input`. The command line has no verb for it |
| `GET /projects/{p}/tasks/{t}/timeline` | `log <task> --json`: `{ slug, entries }`, oldest first. Each entry has `at`, `phase` and a `kind`: `history` (`event`, `from`, `to`, `note`), `session` (`log`, `ended`, `seconds`, `outcome`: what its agent reported, or null), `gate` (`passed`, `checks: [{ name, passed, detail }]`) or `run-failed` (`message`) |
| `POST /projects/{p}/tasks/{t}/{verb}` | `plan`, `build`, `feedback` `{text}`, `answer` `{answers, decisions, comment}`, `close`, `report` `{outcome, reason}`, `advance` |
| `POST /projects/{p}/tasks/{t}/cancel` `{force}` | `cancel`: first stops the agent the scheduler has at work on the task (see [Running agents](#running-agents)), then cancels it as the core does, with the same replies |
| `POST /projects/{p}/tasks/{t}/run` | `run <task>`: starts the task's agent now, ahead of the queue, past `max_agents` and whatever is paused. Answers with the task (as `status`) once the run holds it and has what it needs, before its agent ends. Refused with `no-agent-works` or `blocked` when the next move is not an agent's, `already-running`, `project-not-ready` |
| `GET /scheduler` | `scheduler status`: `{ max_agents, paused, paused_projects, usage_limit_resets_at, claude_usage, running: [{ project, task, log }], queue: [{ project, task, waiting_since, paused, problem }] }`. `usage_limit_resets_at` is until when no agent starts because the Claude usage limit was reached, RFC 3339 UTC with `Z`, or null; `claude_usage` is `{ as_of, five_hour, seven_day }` as the agents' logs last said it (each window `{ percent, resets_at, status }`, `status` `allowed`, `allowed_warning` or `rejected`; a window a later reading lacks keeps its earlier value, and a window past its reset is still reported: clients compare `resets_at` with now), or null before any reading; the server saves it in `claude-usage.json` next to `scheduler.json`, so a restart still reports it; `log` is the name of the log of the session at work; `problem` is why the task's last run did not start or failed. The text of `scheduler status` has a `limit:      the Claude usage limit was reached; agents start again at <usage_limit_resets_at>` line after its `scheduler:` line while the wait holds |
| `POST /scheduler/pause`, `POST /scheduler/resume` `{project?}` | `scheduler pause`, `scheduler resume` (and `run` without a task): for the project named, or for every project; resuming every project also ends the usage limit wait. Answer with the scheduler's state. A project the factory does not know is `project-not-found` |
| `POST /scheduler/queue/move` `{project, task, position}` | new: puts a queued task at the 0-based `position` of the whole queue, across every project, or last when `position` is past the end; the queue keeps that order (see [Running agents](#running-agents)). Answers with the scheduler's state and sends `changed` for the task. A task that is not in the queue (unknown, running, or not waiting on an agent) is `not-found` "task '<task>' of '<project>' is not in the queue"; a missing field or a negative `position` is `invalid-input` |
| `DELETE /projects/{p}/tasks/{t}` | `remove` |
| `GET /projects/{p}/tasks/{t}/gate` | `gate` |
| `GET`/`POST /projects/{p}/tasks/{t}/questions` | `question list`, `question add` |
| `GET`/`POST /projects/{p}/tasks/{t}/findings`, `POST …/findings/fixed` `{ids}` | `finding list`, `finding add`, `finding fixed` |
| `GET /projects/{p}/tasks/{t}/instructions` | `instructions` |
| `GET /projects/{p}/tasks/{t}/plan` | new: `{ slug, files: [{ path, content }] }`, the files under the task's `plan` path in its worktree, each with its path relative to it. Links are not followed, and a plan path that leads out of the worktree (through `..` or a link) has no files: nothing outside the worktree is read |
| `GET /projects/{p}/tasks/{t}/logs` | new: `{ slug, logs: [{ name, bytes }] }`, the agent sessions' logs; with `?name=<name>`, `{ name, content }` of one. With `?follow=true`, a log as Server-Sent Events: one event per line, whose data is the line, from the log's first line, then an event named `end` whose data is `end` (a browser drops an event with no data) once the session that writes it is over (at once for a session that already is). The log is the one named, or else the one of the session at work, or else the newest; a task with no log is `log-not-found`. With `&tail=N` the stream starts with only the last N whole lines written so far (all of them when fewer, none for 0), like `tail -n N -f`, then each new line; for a log that is over, its last N lines, then `end`. Without `tail` the log is sent from its first line |
| `POST /projects/{p}/tasks/{t}/attachments?name=<name>` | `add`, `answer` and `feedback` with `--image`: attaches one image to a task that waits on a human (`illegal-move` otherwise). The body is the image's bytes as they are, not JSON, and `Content-Type` its media type: `image/png`, `image/jpeg`, `image/gif` or `image/webp`, any other (or none) is `invalid-input`. This route alone takes a body of up to 10 MiB; a bigger one is `invalid-input` ("length limit exceeded"). `name` is the name the image was given, `image` when absent. Answers `{ name, media_type, bytes, path }`: the name it is stored under, `<NN>-<stem>.<ext>`, numbered in the order attached, and its absolute path on the server's machine; and publishes `changed` |
| `GET /projects/{p}/tasks/{t}/attachments/{name}` | new: the bytes of one of the task's images, by the name it is stored under, with its media type as `Content-Type`; a name the task does not list is `attachment-not-found` |
| `DELETE /projects/{p}/tasks/{t}/attachments/{name}` | new, no command-line verb: removes one image of a backlog task and answers with it. In another phase `illegal-move` ("cannot remove images from a task in <phase>"); a name the task does not list is `attachment-not-found` |
| `GET /events` | new: the event stream |
| `GET /projects/{p}/tasks/{t}/events` | new: the event stream of one task. A project or a task that cannot be found is refused before anything is streamed, as `GET /projects/{p}/tasks/{t}` refuses it |

**The project and the task** are `{p}`, the project's name under `~/.factory/`, and `{t}`, the task's slug. A `-` in the place of either means "not here":

- `/projects/-/…?project=<name>` and `…/tasks/-?task=<slug>` give the name in the query. That is for a name a path cannot carry as it is: the empty one, `.`, `..`, `-` itself, or one with anything but letters, digits, `-`, `_` and `.`. The server then gets what was typed and refuses it as the core does (`project-not-found`, the slug's `invalid-input`), whatever the verb. The command line sends every such name this way.
- `/projects/-/…?directory=<path>`, with no `?project=`, is the project of the directory the caller works in, as the command line finds it in a repository. Only the absence of a name means "no project": a project called `-` is `?project=-`.

A name in the path wins over the query. `directory` is an absolute path on the server's machine; a relative one is refused (`invalid-input`), and so is the `repository` of `POST /projects`. `GET /tasks` is `list --all`: `?project=` is refused there, as `--all` with `--project` is. Each project in `GET /projects`, `POST /projects` and `GET /tasks` carries its `readiness`, `{ ready, missing }`, `missing` being one sentence per thing the project lacks (see the README's Configuration), and every task view carries `problem`, why the scheduler last failed to start it, or else, for a task waiting on an agent that none runs in a project that is not ready, the `project-not-ready` message as the scheduler's last pass found it, or null, and `agent_started_at`, the RFC 3339 time of the task's latest `agent started` history entry while `agent_running` is true, or null. `factory status` shows it as `agent:        running since <agent_started_at>`. Every task view also carries `pull_request_status`, `{ state: open|merged|closed, review: none|approved|changes-requested, up_to_date, checks: [{ name, result: passed|failed|pending|skipped }] }` as the last watch of the task's pull request read it (null until it did; recording it adds no history and leaves `updated_at` alone, and a watch whose only change is the status still sends `changed`; `review` comes from each reviewer's latest decision, `checks` are in GitHub's order), and `current_log`, the name of the log of the session the server's scheduler has at work on the task (as `running[].log` in `GET /scheduler`), or null. The status of a task (`GET …/tasks/{t}`, `factory status --json`) carries `changes` too, `{ files, insertions, deletions }` the commits of its branch change against its base (`git diff --numstat <base>...HEAD`; a binary file is a file with no lines; uncommitted files are left out), null without a worktree and in every list. A task view carries `title` too, the short name the title agent made for the task (see [Running agents](#running-agents)), or null while it has none; `factory status` shows it as a `title:` line before `description:`, only when there is one.

**Errors** keep the shape and the codes of today's `--json`: `{ "error": "<message>", "code": "<code>" }` (see the error codes in the [README](../README.md#error-codes)). The HTTP status follows the code: `not-found` and the other `*-not-found` codes are 404, `internal` is 500, `server-stopping` is 503 (a `run` the stopping server refuses), `invalid-input` is 400, `origin-not-allowed` and `host-not-allowed` are 403 (a web page that may not call the server, and a name the server does not answer to, see [Security](#security); both are refused before the route is looked at, the origin on every path under `/api`, also one the API has no route for), every other refusal is 409. Every answer of the API's router that is not a success has that shape, also what never reaches the core: a request it cannot read (a body that is not the JSON expected or is over 2 MB, an image over 10 MiB on the attachments route, a query, a name in the path that is not UTF-8) is `invalid-input`, 400; a route it does not have, or a verb of a task it does not know, is `not-found`, 404; a route asked with a method it does not take is `not-found` too, with status 405, the one status that does not follow from the code. The one exception is below the router: the HTTP layer refuses a malformed request, or a request line over about 64 KB, with a bare status and no body (400, 414), which the command line reports as `internal`. A failed gate and an `advance` that did not move the task are a 200 with their normal view and nothing added, as they exit 1 today with no code: the client reads `passed` in the gate's view and `moved` in the advance's, prints the view and exits 1 when it is false.

**Events** are Server-Sent Events whose data is `{ "project", "task", "kind" }`, where `kind` is `changed`, `waits-on-human`, `agent-started`, `agent-finished` or `run-failed`. `changed` is sent after each command that succeeded, and `waits-on-human` after it when the command made the task's next move a human's; a task that is added waiting on a human only gets `changed`. `waits-on-human` is sent once for each time a task's next move becomes a human's, whoever made it so: when an agent leaves its own task to a human (`report … needs-human`), the command says it and the end of the session does not say it again. `task` is null for `init`, and for the `changed` a scheduler pass sends when it finds a project's readiness changed since its last pass (not on its first pass, and not while it stays the same). A run of the scheduler sends `changed` then `agent-started` when it starts an agent's session (starting it is recorded on the task), and when the session's phase ends `agent-finished`, `changed` and, if the task is now a human's and no command said so already, `waits-on-human`. A run that fails once it holds the task, in its preflight too (a client that read the task meanwhile saw an agent running it), sends `agent-finished` if a session was at work, then `changed`, then `run-failed` when the scheduler records a problem for the task: the reason is the task's `problem`. A run refused because its project is not ready, already running elsewhere, or stopped with the server records no problem and sends no `run-failed`. Pausing and resuming the scheduler send no event. A listener gets the events from when it connects: it asks the API for the state first. They replaced the desktop app's file watcher: the server is the only writer, so it knows every change as it makes it, and it never has to watch a folder.

## Running agents

The server replaces `factory run` in a terminal with a scheduler.

- **It picks up work by itself.** When the server starts, after every event, and at least every `[server] pass_interval_secs` seconds (10 by default, so a task another process lets go of is not left waiting), every task whose next move is an agent's (`waits_on = agent`) and that no agent runs is started. A human verb needs no `factory run` after it: `build` or `answer` is enough, and the scheduler starts the agent. This is iteration 5 of the [roadmap](roadmap.md).
- **Concurrency is limited.** `[server] max_agents` in `~/.factory/server.toml`, 3 by default. Tasks wait in the order they started waiting: the one whose last change is oldest goes first.
- **The queue can be reordered.** `POST /scheduler/queue/move` (the board's Queue dialog, by drag and drop) puts a queued task at a place of the queue and pins the whole queue as it then stands: those tasks go first, in that order, and tasks that start waiting later go after them, by the usual order. The order is saved in `scheduler.json` as `"queue_order": [{"project", "task"}]` before it takes effect (a move that cannot be saved fails); a file without it means no task was moved. A task keeps its place only while it stays queued: once a run takes it, from the queue or by `run`, or the scheduler finds it no longer waiting on an agent, its place is forgotten, and when it waits again it joins the queue by the usual order. A forgotten place that cannot be saved still holds, said on the server's error stream.
- **It can be paused,** for one project or for all of them, so the lab stops spending tokens without cancelling anything. An agent at work finishes its phase; the task's next phase waits. Once the pause is answered no agent starts for what is paused. The pauses are kept in `~/.factory/scheduler.json`, next to `server.toml`, so a restart does not forget them. Resuming everything also resumes the projects paused by name.
- **It waits for the Claude usage limit to reset.** A session that ends having hit the usage limit (read from its log, see [How it works](how-it-works.md)) counts no round, and its run ends after that phase. The scheduler then starts no agent from the queue, and lets no run go on to its next phase, until the reset time, or 15 minutes from then when the log gives none or one already past; a later wait is kept over an earlier one. The wait is saved in `scheduler.json` as `"usage_limit_resets_at": "<RFC 3339 UTC>"` (a file of an earlier version, without it, means no wait), so a restart keeps waiting. One that cannot be saved still holds, and the server says `factory server: could not save the usage limit wait: <reason>` on its error stream. `run <task>` is not held, and `resume` without a project ends the wait.
- **Each run is the same as before the server:** preflight, run lock, a fresh `claude -p` per phase, the gate after it. The code is `TaskRunner`, called from a thread of the server instead of from the command line.
- **`run` stays as a request** to start a task now: ahead of the queue, past `max_agents`, and whatever is paused. Its run takes one of the `max_agents` places like any other, so while it works fewer tasks are taken from the queue: `run` jumps the queue, it does not add a place. A task started this way is driven through its phases even while the scheduler is paused.
- **A task that cannot start does not stop the others.** One whose run cannot start, or ends in an error, stays in the queue with why (`problem` in `GET /scheduler`, and on the task in `GET …/tasks/{t}`, `GET …/tasks` and `GET /tasks`). A queued task of a project that is not ready has the `project-not-ready` message as its `problem` in `GET /scheduler` and on its task view (a problem recorded for the task wins), but nothing is recorded against it: it is started by itself once the project is ready. The scheduler leaves it alone until the task changes, or until `run` or `resume` asks again, so a broken task is not retried on every event. If the tasks themselves cannot be read, the scheduler starts nothing and says why on the server's error stream; `GET /scheduler` then fails with the same reason.
- **It titles tasks.** A description can be long, so the board names each task by a short title. After an `add` the server asks the title agent, in the background, for a title of a few words: the agent's `[agent] command` (`claude` by default) run as `--print <prompt> --output-format text --model sonnet --permission-mode dontAsk`, in the temp dir, with no tools, stopped after two minutes. The add answers at once with no title; once the title is stored the server sends `changed`. An `edit` that gives a backlog task a new description clears its title, and the server makes it again the same way; a title made from a description edited since is dropped. When the server starts it titles, one at a time, the tasks that have no title and are neither closed nor cancelled. Titling does not change `updated_at` or the history. A title agent that fails only leaves the task untitled, shown by its description: the add stands, and the server says `factory server: no title for <project>/<slug>: <why>` on its error stream; the next start tries again.
- **A cancel stops the task's agent first.** `POST …/cancel` lets the task's run start no further agent, stops the session at work on it (SIGTERM to its process group, 5 seconds, then SIGKILL), waits up to 10 seconds for it to end, and only then cancels. Every other session is left alone. Until the cancel answers, no run starts for the task, from the queue or by name (`already-running`). The stopped run fails with "the agent was stopped: its task was cancelled" in the task's factory log, with no stall, no `problem` and no `run-failed`. A cancel refused after its agent was stopped (`work-would-be-lost`, say) leaves the task in its phase with the problem "the agent was stopped for a cancel that was refused: <why>", so the scheduler does not start it again behind the human's back.
- **A restart loses no work.** Agents are children of the server, and it stops them when it stops: the work stays in the worktree, the task stays in its phase with nothing counted against it, and the scheduler starts a fresh agent when the server is back.

## Where things live

Everything is on the lab:

- `~/.factory/` exactly as today: configs, task records, questions, findings, logs, locks, playbooks.
- The repositories the factory is set up for, and their worktrees.
- The credentials agents and gates use: the `claude` login and the `gh` login, which git pushes with too: the logins of the user the service runs as (see [Running on the lab](#running-on-the-lab)).

A task's `task.json` keeps what its agents spent, as `usage`: `{ planning, building, verification, publishing, review }`, each `{ cost_micros, seconds }` (revise counts as review; the title agent is not counted). Each session is added when it ends: its cost from its log's `result` line (0 without one) and its duration. The archive and its stats read only this. When the server starts it fills `usage` once, from the logs, for every task stored without it; a project it cannot do that for is said on the error stream (`factory server: could not backfill the usage of <project>: <reason>`) and tried again at the next start.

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
  - a setting for the server's address, kept in the window's `localStorage`: the app carries its own copy of the front end, so it has to be told where the server is. Without one it talks to `http://127.0.0.1:7777`. The web UI has no such setting: it talks to the server that served it;
  - a system notification each time a task starts waiting on you: one for each `waits-on-human` event, naming the project, the task and why. Clicking it opens the task. A page in a browser asks for nothing and shows nothing. See [desktop-app.md](desktop-app.md#notifications);
  - "open the worktree": a setting names the lab's SSH host, and the app opens VS Code over SSH there (`vscode://vscode-remote/ssh-remote+<host><path>`). With no host set it opens the path on this machine (`vscode://file<path>`), which is right when the server runs here.
- **The plan, the questions and the verification report** come from the API as data. That was needed anyway (S6, S7 in [desktop-app.md](desktop-app.md)); with a remote server there is no worktree on the laptop to open instead.

## Running on the lab

The server runs on the lab as a systemd user service, `deploy/factory.service`, installed in `~/.config/systemd/user/`. It runs the `factory` binary built with the web UI and installed with `cargo install` (`~/.cargo/bin`), as the lab's user, with that user's tools and logins. The steps are in the [README](../README.md#running-on-a-server).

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
- **What the agents find** is the unit's `PATH`: `~/.cargo/bin`, `~/.local/bin` and the system's. A project whose gates need more (a toolchain, a database client) has it installed on the lab, on that `PATH`; `~/.config/factory/factory.env` can set another `PATH`, and `FACTORY_HOME`. The agents' `claude` does not update itself (`DISABLE_AUTOUPDATER=1`): it changes when the user updates it.
- **It comes back by itself** when it fails and after a reboot. Stopping it (`systemctl --user stop factory`) stops the agents as stopping the server does (see [What the command line becomes](#what-the-command-line-becomes)): SIGTERM goes to the server alone (`KillMode=mixed`), which stops its agents itself; whatever is left after 30 seconds is killed.
- **Upgrading** is `scripts/update-factory.sh`: it builds the web UI and the binary from the checkout, then stops the service, installs the binary in `~/.cargo/bin` and the unit if it changed, starts it and waits for it to answer. A failed build stops nothing. A restart loses no work (see above).
- **The name it is reached by.** By the tailnet address everything works as it is. By a MagicDNS name (`http://lab:7777`), the name goes in `allowed_hosts` in `~/.factory/server.toml` first (see [Security](#security)).

## Security

- **The server binds to `127.0.0.1` and to the addresses it is given,** on the lab the tailnet address; never to every interface by default. Tailscale ACLs decide which devices reach it. `--allow-all-interfaces` exists for when something in front of the server decides what is reachable; the lab does not use it: it listens on the tailnet address and `127.0.0.1` (see [Running on the lab](#running-on-the-lab)).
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
- **Agents can call any verb.** Their allowlist has `Bash(factory *)`, so an agent could approve its own plan with `factory build`. Not built yet, and planned for later (see [Decided](#decided)): the server would give each agent a token scoped to its task and to the agent verbs (`report`, `gate`, `question add`, `finding add`, `status`, `instructions`), and refuse human verbs from it.
- **HTTPS** through `tailscale serve`, when the phone needs it (web push requires it).

## Order of work

Each step is usable on its own.

1. **One API in the core.** Done. A `Command` per verb that changes state and a `Query` per verb that reads, returning views and the coded errors (`factory_core::api`). Each is sent with a project selector: the caller's directory and, optionally, a project's name. The command line calls it in-process. A refactor: no behaviour changes. `run` is not part of it: it is a request to the server's scheduler (step 3).
2. **`factory serve`, without agents.** Done. A `factory-server` crate serving that API and the event stream, with the plan and the logs of a task as data. The command line is a client over HTTP; its tests call the API in-process, behind the same trait.
3. **The scheduler.** Done. The server runs agents; `factory run` is a request. Concurrency and pause.
4. **The app as a client.** Done. The `Factory` implementation over HTTP and the event stream; the file watcher is gone. The server answers the app's window across origins (see [Security](#security)). The human verbs, the plan and the agents' logs come from the API.
5. **The web UI and the lab.** Done. The server serves the front end (the `web-ui` feature); it runs on the lab as a systemd user service (`deploy/factory.service`), reached over Tailscale from the laptop and the phone. See [Running on the lab](#running-on-the-lab).
6. **Notifications.** Done on the desktop, from the event stream (`tauri-plugin-notification`). The phone is left: web push, or a push service such as ntfy (see [Open decisions](#open-decisions)).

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
