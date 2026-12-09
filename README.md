# factory

A CLI that moves tasks through the phases of a software factory: from an idea in the backlog, through planning, building, verification and publishing, to a pull request it watches through review and merges.

The binary owns the rules: task state, legal moves, gates and round caps. Agents do the work of a phase and report its outcome; the factory checks the gate itself and decides whether the task may move. Nothing an agent says is trusted without the gate.

The binary also starts the agents: its server spawns a fresh headless agent for each phase of every task that waits on one, waits for it, and goes on until the task waits on you. [docs/how-it-works.md](docs/how-it-works.md) walks through it with diagrams.

The factory runs as a server, `factory serve`, on the machine that holds the repositories; every other verb, the desktop app and a browser are its clients. See [docs/server.md](docs/server.md#the-shape), and [Running on a server](#running-on-a-server) for an always-on machine.

## Requirements

- `git`: every task gets its own worktree and branch.
- [`openspec`](https://github.com/Fission-AI/OpenSpec): for the OpenSpec playbooks, whose plans are OpenSpec changes, validated by a check the project declares. The factory itself knows no plan format.
- [`claude`](https://claude.com/claude-code) (Claude Code): the agent of each phase is a `claude -p` process. Another program can be declared in the config.
- [`gh`](https://cli.github.com/), authenticated: pull requests are opened, watched, answered, merged and closed through it.

## Install

```bash
cargo install --path crates/factory-cli
```

That binary serves the API only. For `factory serve` to also serve the board as a web page at `/`, build the front end first and then the binary with the `web-ui` feature (this is the one build that needs `npm`; its tests are `cargo test -p factory-server --features web-ui`, after `npm run build`):

```bash
(cd apps/desktop && npm ci && npm run build)
cargo build --release --locked -p factory-cli --features web-ui    # or: cargo install --locked --path crates/factory-cli --features web-ui
```

## Repository layout

| Path | What it is |
|---|---|
| `crates/factory-core` | The library: the factory's rules (task state, legal moves, gates, round caps) and the API every front end calls. |
| `crates/factory-server` | `factory serve`: the core's API over HTTP, the stream of what changed, the scheduler that starts the agents, and, with the `web-ui` feature, the board as a web page. |
| `crates/factory-cli` | The `factory` binary: `serve`, and one thin command per verb, which parses arguments, sends the verb to the server and prints. |
| `apps/desktop` | The board: Tauri with React and TypeScript, a client of the factory server. See [docs/desktop-app.md](docs/desktop-app.md). |
| `deploy/` | The server as a systemd user service, for an always-on machine. See [Running on a server](#running-on-a-server). |
| `e2e-tests/` | The end-to-end suite: the board in a browser (Playwright) against a real `factory serve`, with a scripted agent and a fake `gh`. See [docs/testing.md](docs/testing.md#end-to-end). |
| `scripts/` | Scripts for working on the factory: `run-tests.sh` runs the test suites, the same way locally and in CI (see [docs/testing.md](docs/testing.md)); `update-factory.sh` builds it and (re)installs the service; `run-desktop.sh` runs the desktop app from the checkout (`tauri dev`); `cost-report.py` prints what the agents cost (see [Configuration](#configuration)). |
| `.github/` | CI, on every push to `main` and every pull request: `scripts/run-tests.sh --ci`, and `openspec-archived`, which fails while `openspec/changes/` holds a change not archived. |
| `skills/` | The agent skills, one per phase, and the `factory-next` driver. |
| `docs/` | What the factory is and how it is built. |
| `openspec/` | The factory's own specs (`specs/`, what it does now) and the changes in flight (`changes/`), planned and archived with [OpenSpec](https://github.com/Fission-AI/OpenSpec). The `openspec-*` skills under `.claude/skills/` (linked to `.agents/skills/`) drive them. |
| `playbooks/` | This repository's own playbooks, kept to be reviewed: `openspec-plan`, `rust-build`, `rust-audit` and `pr-with-evidence`, flat files with no revise playbook. The full sets (`rust/`, `typescript/`, `shared/`) are in the [factory-playbooks](https://github.com/sergigp/factory-playbooks) library. See [playbooks/README.md](playbooks/README.md). |

## Quick start

```bash
factory serve &                                # the server: every other command talks to it, and it runs the agents
factory init                                   # create ~/.factory/<project>/config.toml
factory add "Add rate limiting to the API"     # capture a task in the backlog: add-rate-limiting-api
factory plan add-rate-limiting-api             # worktree + branch; an agent plans, until the task waits on you
factory answer add-rate-limiting-api Q1=a      # if it asked: answer, and planning goes on
factory build add-rate-limiting-api            # the plan is good: agents build, verify and open the pull request
factory approve add-rate-limiting-api          # only if its route is human: then the factory merges it and removes worktree + branch
```

Every command but `serve` is a request to the server: `FACTORY_SERVER`, else `server` in `~/.config/factory/client.toml`, else `http://127.0.0.1:7777`. Nothing starts the server for you: without one a command fails with `server-unreachable`. The agents use the command line too: the server tells each one its own address in `FACTORY_SERVER`.

Your commands only change the task's state; the server's scheduler starts the agents. Whenever a task's next move is an agent's it starts one, the task that waits longest first and at most `max_agents` at once (3, unless `~/.factory/server.toml` says otherwise), and drives the task until it waits on you (`factory list --waiting`). `factory scheduler status` shows what runs and what waits, `factory scheduler pause` stops it starting agents, and `factory run <task>` starts one task now. `factory status <task>` shows the phase and the legal next commands. The phases need playbooks declared first: see [Configuration](#configuration).

## Running on a server

The factory can run on a machine that is always on (a home lab), as a systemd user service, and be reached over [Tailscale](https://tailscale.com) from a laptop and a phone. The machine needs systemd, Tailscale up, and what the agents use: `git`, `gh`, `claude`, `openspec`, and whatever your projects' checks need (a toolchain, say). [docs/server.md](docs/server.md#running-on-the-lab) says why it is made this way.

On the server, as the user the factory runs as, in a clone of this repository:

```bash
claude                                                             # log in once (/login): the agents' login
gh auth login && gh auth setup-git                                 # git pushes over HTTPS with gh's login

scripts/update-factory.sh                                          # builds, installs factory and its service, starts it; the server creates ~/.factory
sudo loginctl enable-linger "$USER"                                # start at boot, without a login
ln -s <path of a playbooks library> ~/.factory/playbooks          # the whole library, sets and references

factory init --repository <path of a clone>
```

`factory init` lists what the project still misses. It runs nothing until its `config.toml` (`~/.factory/<project>/config.toml`) declares a playbook for each phase, and the checks and commands its gates need: see [Configuration](#configuration).

The service waits for the tailnet address (`tailscale ip -4`) and listens on it and on `127.0.0.1:7777`, nowhere else. It comes back when it fails and after a reboot. Logs: `journalctl --user -u factory -f`. Its `PATH` is `~/.cargo/bin`, `~/.local/bin` and the system's: if `claude`, `openspec` or a toolchain live elsewhere, or to set `FACTORY_HOME`, put `PATH=…` / `FACTORY_HOME=…` in `~/.config/factory/factory.env` and `systemctl --user restart factory`. To upgrade, pull and run `scripts/update-factory.sh` again: it builds first (a failed build leaves the running server alone), then stops the service, replaces the binary and the unit, and starts it.

From elsewhere on the tailnet:

- **The laptop:** `export FACTORY_SERVER=http://<tailnet address>:7777` (or `server` in `~/.config/factory/client.toml`), and name the project: `factory --project <repository> list`. The desktop app takes the same address in its settings.
- **The phone:** open `http://<tailnet address>:7777`: the board, with what waits on you first.

By its tailnet IP address the server answers as it is. To reach it by its MagicDNS name (`http://lab:7777`), list the name first, in `~/.factory/server.toml` on the machine, and restart (`systemctl --user restart factory`); otherwise it refuses with `host-not-allowed`:

```toml
[server]
allowed_hosts = ["lab", "lab.example.ts.net"]
```

## Phases

A task goes through these phases in order:

1. `backlog`: you captured it.
2. `planning`: an agent plans it, asking you questions if it needs to.
3. `ready-to-build`: the plan waits for you: `build`, or `feedback`.
4. `building`: an agent implements the plan.
5. `verification`: a fresh agent audits the implementation and fixes it.
6. `publishing`: an agent pushes the branch and opens the pull request.
7. `review`: the factory watches the pull request.
8. `revise`: an agent answers its comments, resolves conflicts and fixes CI, then back to review.
9. `merging`: the factory merges it and removes the worktree and branch.
10. `closed`. A task can be `cancelled` from any phase before that.

An agent ends its phase with `factory report`; the factory checks the phase's gate before the task moves, counts a failed one as a round, and past the round cap blocks the task until you `answer`. [docs/phases.md](docs/phases.md) has the [flow](docs/phases.md#flow), the outcomes and [merge routes](docs/phases.md#routes), the [gates](docs/phases.md#gates) and the [round caps](docs/phases.md#loops-inside-a-phase).

## Commands

All commands accept `--json` for machine-readable output; an error is then `{ "error": "<message>", "code": "<code>" }` (see [Error codes](#error-codes)). A command line that does not parse prints its usage and exits 2, without contacting the server; any other failure exits 1.

Every command acts on the repository you are in, which the server finds from your directory: that works on the server's machine. `--project <name>` picks a project by its name under `~/.factory/` instead, from any directory and from another machine (`factory projects` lists them); `init` ignores it and takes `--repository` instead.

| Command | What it does |
|---|---|
| `serve [--listen <address>]… [--allow-all-interfaces]` | Start the factory server: the HTTP API every other command is a client of, and the scheduler that starts the agents. Listens on `127.0.0.1:7777` by default; repeat `--listen` for more addresses, like the machine's tailnet address. Refuses `0.0.0.0` and `::` unless `--allow-all-interfaces` is given. Stopping it (SIGTERM, Ctrl-C, closing its terminal) stops the agents at work: their tasks stay in their phase, and a fresh agent is started for each when the server is back. |
| `init [--repository <path>]` | Set the factory up for the current repository (keeps an existing config), or for the one at `--repository`, an absolute path on the server's machine: that is how a project is set up from another machine. Nothing is written inside the repository. |
| `config` | Show the configuration in effect. |
| `projects` | List every project the factory is set up for, from any directory. |
| `add <description> [--slug <slug>] [--image <path>]…` | Capture a task in the backlog. The slug names the task and its branch. Left out, it is derived from the description: transliterated to ASCII, filler words (`a`, `the`, `to`, `with`…) dropped, at most 5 words, each added only if the slug stays within 50 characters. The task also gets a number, and a title that a title agent (the `[agent] command`, with `--model sonnet`) makes in the background. `--image`, repeated, attaches images for the agents (PNG, JPEG, GIF or WebP, at most 10 MiB each, the type from the extension): every one is read and checked before the task is added, then attached in order. |
| `edit <task> <description>` | Rewrite the description of a task in the backlog, and only there. A new description clears the title, which the title agent makes again; the same description changes nothing. |
| `list [--waiting] [--all]` | One short row per open task: `#29  planning  needs you · 18m  <title>` (number, phase, who it waits on or the agent running with how long, title). `--waiting` shows only those whose next move is yours: backlog, plan to judge, blocked, or a pull request waiting for your approval. `--all` adds the tasks closed or cancelled in the last 7 days. Tasks of other projects are not listed: be in the repository or use `--project`. |
| `list --archived [--sort S] [--offset N] [--limit N]` | List the tasks closed or cancelled before the last 7 days, a page at a time (`--limit` 1 to 200, 50 by default), with their agent time and cost: newest first, or by `--sort` `cost` or `longest`. |
| `status [<task>] [--full] [--cost] [--all]` | What is going on with a task: `#29 <title>`, phase, who it waits on and since when, the blocked reason, the PR, the first lines of the description, the open questions and findings, the last 5 activity lines and the next commands (the human ones, by number). `--full` adds the whole description, worktree, branch, files, plan, playbook, route and every next step; `--cost` the usage and cost per phase; `--all` both. |
| `history [<task>] [--absolute]` | Show everything that happened to a task, oldest first, with relative times (`5m ago`); `--absolute` prints the stamps. |
| `log [<task>] [--absolute]` | Show the task's timeline, oldest first: its history, its agent sessions with how each ended and what it reported, the runs that failed and each gate round with its checks. Relative times, or absolute stamps with `--absolute`. |
| `show [<task>] [<doc>]` | Print one of the task's documents as plain Markdown, to pipe to `glow` or `less`: `request`, `proposal`, `design`, `specs`, `tasks`, `questions`, `findings` or `pr`. On a terminal with `fzf`, a doc left out is picked among those the task has. |
| `attach [<task>]` | Follow what the task's agent is doing, without starting or stopping it: the last 20 lines of its session, then each tool call and failure as one short line, and the moves of the task, until the session ends. Ctrl-C only detaches. |
| `run [<task>] [--follow]` | Ask the server to start the task's agent now: ahead of the tasks that wait for one, past `max_agents`, and even if the scheduler is paused. Its run takes one of the `max_agents` places: it jumps the queue, it does not add a place. The server then drives the task for as long as the next move is an agent's: a fresh agent for its phase, the gate, the next phase. Prints the task and returns once the run holds it; with `--follow`, stays and prints what happens to the task (on the error stream) until its next move is not an agent's, then prints the task. Refused unless the next move is an agent's and the project is ready (`project-not-ready`, see [Configuration](#configuration)): every agent phase needs a usable playbook, not only the task's phase and the ones after it. For a task in review or merging, watches its pull request now instead, whatever `poll_secs` says; `--follow` then follows it through review, revise and merging until the factory merges or closes it. Without a task, resumes the scheduler (as `scheduler resume`: with `--project`, that project only) and prints its state. |
| `scheduler status` | Show whether the scheduler is paused, the agents at work and the tasks that wait for one, in the order they will be started. A task whose agent could not be started, or whose run ended in an error, is shown with why: the scheduler leaves it until the task changes, or until `run` or `scheduler resume` asks again. With `--project`, only that project's tasks and pause by name (whether everything is paused is still shown). |
| `scheduler pause` | Stop starting agents: for every project, or with `--project` for that one. The agents at work finish their phase; nothing is cancelled. The pause survives a restart of the server. |
| `scheduler resume` | Start agents again: for every project, also the ones paused by name, or with `--project` for that one. A project resumed by name stays paused while every project is: the command says so on the error stream. |
| `instructions <task>` | Print what the agent of the task's current phase is told. |
| `plan <task>` | Backlog → planning; create the task's worktree and branch from the base branch. |
| `build <task>` | Ready-to-build → building: you approve the plan. |
| `feedback <task> <text> [--image <path>]…` | Ready-to-build → planning, with feedback on the plan. `--image` attaches images first, as with `add`. |
| `report <task> <outcome> [--reason <text>] [--complexity <low\|medium\|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]]` | An agent says how the current phase ended: `done`, `plan-gap` or `needs-human`. The last thing it does. The risk flags go with `done` in publishing and revise, and decide the merge route. |
| `gate <task>` | Check the current phase's gate without moving the task. |
| `advance <task>` | Act on the reported outcome: check the gate and move the task. The server does this itself after each agent; the command is for driving a task by hand. |
| `answer [<task>] [Q1=<answer>…] [F2=fix\|leave\|plan…] [comment] [--image <path>]…` | Answer a blocked task so it resumes in its phase. With no answers on a terminal with `fzf`, it asks each open question and each finding that waits for a decision in fzf (the recommended entry first, then `own answer…`), then a comment, and sends everything at once. `--image` attaches images first, as with `add`. Questions by id, with an option's letter or your own words; the task stays blocked while a question is still open, and a comment alone is refused with `questions-pending` until every question has an answer. Findings of verification or revise by id: `fix`, `leave`, or `plan` when the code is right and the plan must change; `plan` is refused in review and revise (`plan-not-allowed`). The task stays blocked while a finding still waits for a decision. |
| `question add <task> --question … [--context …] [--option …]… --recommendation …` | Ask a human something. |
| `question list <task> [--open]` | List what a task asked, with the answers. |
| `finding add <task> --severity … --category … --location … --summary … --status … [--risk … --recommendation …]` | Record something verification or revise found. |
| `finding list <task> [--markdown]` | List a task's findings, the worst first. `--markdown` prints the verification report for the pull request. |
| `finding fixed <task> <id>…` | Mark findings as fixed: the ones a human decided to fix, and the `plan-gap` ones once the plan covers them. |
| `comment <task> <comment-id> <done\|question\|follow-up\|finding> --note "<line>" [--reply "<text>"] [--finding <id>] [--question <id>]` | An agent records what it did with a comment of the pull request, in revise. With `--reply` the factory posts the answer in the comment's thread; `follow-up` creates a backlog task linked to this one. |
| `comments <task>` | List the comments of a task's pull request, with their outcomes. |
| `route <task> <human\|auto> [--reason <text>]` | Set the merge route: `human` always, `auto` only when no rule forces `human`. |
| `approve <task>` | Approve the pull request of a task in review with route `human`: posts an `/approve` comment, and the factory merges it at its next watch. |
| `close <task>` | Review or merging → closed, once its pull request is merged: remove the task's worktree and branch. The factory closes merged tasks itself; this is for one it left, such as a task blocked in merging by uncommitted files. |
| `cancel <task> [--force]` | Close the task's open PR and remove its worktree; the branch is kept. Refuses if there are uncommitted files, unless `--force`. |
| `remove <task>` | Delete the record of a backlog, cancelled or closed task, freeing its slug. |

Every `<task>` is the task's number (`29` or `#29`) or its slug. The numbers are looked up among the project's open and recently ended tasks, then in its archive. Where the table shows `[<task>]` (every verb for a human except `feedback`, `edit` and `route`), leaving it out on a terminal with `fzf` on the `PATH` opens fzf over the open tasks; Esc cancels (`cancelled` on stderr, exit 130). Without a terminal, or with `--json`, it is a usage error. The human verbs (`add`, `edit`, `plan`, `build`, `feedback`, `approve`, `route`, `run <task>`, `close`, `cancel`, `answer`) print one or two lines, like `#29 plan approved · building · queued`; `--json` prints the whole task as before. Human text is cut or wrapped to the terminal's width (80 when piped), shows times as `18m ago`, and is coloured only on a terminal without `NO_COLOR`. `report`, `gate`, `advance`, `instructions`, `comment`, `question add`, `finding add` and `finding fixed` are for agents: they are left out of `factory --help` and still run, with their own `--help`, and agents keep passing slugs and explicit arguments.

### Error codes

With `--json`, every refusal carries a code naming what kind of refusal it is. **Codes are stable: once written they are never renamed. Messages are for people and may change.** Without `--json` only the message is printed. A failed gate, and an `advance` that did not move the task, exit 1 but print their normal view with no code.

| Code | When |
|---|---|
| `not-found` | The task does not exist. The server also answers it for a route it does not have, a verb of a task it does not know, and a route asked with a method it does not take. |
| `already-exists` | A task with that slug already exists (`add`). |
| `illegal-move` | The command is not legal for a task in its phase. |
| `invalid-outcome` | The reported outcome is not valid in the task's phase. |
| `blocked` | The task is blocked waiting on a human. |
| `not-blocked` | `answer` on a task that is not blocked. |
| `no-outcome-reported` | `advance` before the phase reported an outcome. |
| `missing-reason` | A `plan-gap` or `needs-human` report without `--reason`. |
| `work-would-be-lost` | `cancel` would lose uncommitted files in the worktree (pass `--force`), or `close` would (commit or delete them first). |
| `pull-request-not-merged` | `close` while the task's pull request is not merged. |
| `risk-not-reportable` | `--complexity` reported other than with `done` in publishing or revise. |
| `human-route-required` | `route auto` while a rule keeps the route `human`; the message lists them. |
| `comment-not-found` | The comment does not exist. |
| `no-agent-works` | No agent works in the task's phase: nothing to run or instruct. |
| `project-not-ready` | `plan`, `build` or `run` in a project that is not ready (see [Configuration](#configuration)); the message lists everything it misses. |
| `already-running` | An agent is already running the task. |
| `server-stopping` | `run` while the factory server is stopping: it starts no agent. Run it again once the server is back. |
| `not-initialised` | The factory is not set up in this repository; run `factory init`. |
| `decisions-pending` | Findings still wait for a decision after `answer`. |
| `questions-pending` | `answer` with only a comment while questions still wait for an answer. |
| `not-askable` | A question asked in a phase no agent works in. |
| `question-not-found` | The question does not exist. |
| `attachment-not-found` | The task has no image by that name. |
| `question-not-open` | The question is not open: already answered, or left to the recommendation by an earlier version of the factory (`defaulted`). |
| `single-option` | A question with exactly one option. |
| `too-many-options` | A question with more than 26 options. |
| `unknown-recommendation` | The recommendation is not one of the options' letters. |
| `not-in-verification` | Findings recorded or decided outside verification or revise. |
| `plan-not-allowed` | `F<n>=plan` on a task in review or revise: once its pull request exists, a task does not go back to planning. |
| `finding-not-found` | The finding does not exist. |
| `recorded-as-to-fix` | A finding recorded as `to-fix`; only a human decides that. |
| `missing-assessment` | A finding that needs a decision, without `--risk` and `--recommendation`. |
| `nothing-to-decide` | A decision on a finding whose status it would not change. |
| `not-to-fix` | `finding fixed` on a finding that is neither `to-fix` nor `plan-gap`. |
| `playbook-not-declared` | No playbook declared for the phase in the config. |
| `playbook-not-found` | The declared playbook file does not exist. |
| `playbook-wrong-phase` | The playbook is written for another phase. |
| `project-not-found` | `--project` names a project the factory is not set up for. |
| `not-in-repository` | Run outside a git repository without `--project`. |
| `origin-not-allowed` | The API was called by a web page of an origin the server does not allow (see `allowed_origins` in `server.toml`). The command line never gets it. |
| `host-not-allowed` | The server was reached by a name it does not answer to: use its IP address, or add the name to `allowed_hosts` in the server's `server.toml`. |
| `log-not-found` | The API was asked for an agent's log the task does not have. |
| `server-unreachable` | No factory server answers at the address the command line uses; the message names the address, where it came from and how to set it. |
| `api-version-mismatch` | The server speaks another version of the API than the command line; the message names both versions. |
| `invalid-input` | An argument is malformed or missing: a bad slug, id, severity, outcome, an empty text, conflicting flags. |
| `internal` | Anything unexpected: a file that could not be read or written, a failed `git` or `gh` call. |

## Configuration

`factory init` writes `~/.factory/<project>/config.toml`, where the project is named after the repository's directory:

```toml
repository = "/path/to/the/repository"   # the project's identity
base_branch = "main"
# worktrees_dir = "~/somewhere"    # absolute, ~, ~/..., or relative to the repo root
                                   # (relative puts worktrees inside the repository)

# Per phase: the playbook its agent follows, <name> for ~/.factory/playbooks/<name>.md
# or <set>/<name> for ~/.factory/playbooks/<set>/<name>.md (the project is not ready
# while any phase has none), and checks, commands the factory runs, in the
# order written, before the task may leave the phase. {task} stands for the task's slug.
[planning]
playbook = "typescript/plan"
plan = "openspec/changes/{task}"   # where a task's plan goes, shown in `factory status`
checks = { "plan validates" = "openspec validate {task} --type change --no-interactive" }
[building]
playbook = "typescript/build"
[verification]
playbook = "typescript/audit"
[publishing]
playbook = "shared/publish"
[revise]
playbook = "typescript/revise"

# How the factory watches a task's pull request, and whether it merges it alone:
# see docs/playbooks.md#review-and-merging.
[review]
auto_merge = "low"                 # never (the default), low, medium or high: the highest complexity that merges alone
human_paths = ["migrations/**"]    # files that always need a person
# human_checks = { "coverage kept" = "..." }   # a person is needed when one exits non-zero
# bots = ["coderabbit"]            # logins whose comments and approvals are a bot's
max_rounds = 3                     # revise rounds before a person is needed
poll_secs = 60                     # seconds between two watches of a pull request
[merging]
# method = "squash"                # squash, merge or rebase; default: the first the repository allows

# Commands added to the gates of building, verification and revise, where code may have changed.
[commands]
build = "cargo build"
test = "cargo test"
lint = "cargo clippy -- -D warnings"

# How the factory starts the agent of a phase, and what it may use with nobody
# present to approve it. `factory init` writes these defaults.
[agent]
command = "claude"
timeout_minutes = 60   # at least 1
allowed_tools = ["Read", "Edit", "Write", "Glob", "Grep",
                 "Bash(git *)", "Bash(gh *)", "Bash(factory *)", "Bash(openspec *)"]
# model = "opus"          # --model; left out, Claude Code's default
# effort = "high"         # --effort; left out, no flag
# tools = ["Read", "Bash"] # --tools: the built-in tools the session loads; left out, all
# mcp_servers = ["playwright"] # only these MCP servers, by name, from Claude Code's MCP
#                         # config; [] loads none; left out, Claude Code's usual ones
```

A phase may override any of `model`, `effort`, `timeout_minutes`, `allowed_tools`, `tools` and `mcp_servers` in a table of its own. Each key it sets replaces `[agent]`'s (a phase's `allowed_tools` replaces the list, it does not add to it); each key it leaves out keeps `[agent]`'s. `command` is `[agent]`'s only.

```toml
[agent]
model = "opus"
allowed_tools = ["Read", "Edit", "Write", "Glob", "Grep", "Bash(git *)"]

[building.agent]
model = "sonnet"
effort = "medium"
timeout_minutes = 90
allowed_tools = ["Read", "Edit", "Write", "Glob", "Grep", "Bash(git *)", "Bash(npm *)"]
tools = ["Read", "Edit", "Write", "Glob", "Grep", "Bash"]
mcp_servers = []

[publishing.agent]
model = "sonnet"
mcp_servers = ["playwright"]
```

`tools` decides what is loaded into the agent's prompt; `allowed_tools` decides what may run without asking. With `mcp_servers` set, the agent gets `--strict-mcp-config` and, for a non-empty list, `--mcp-config` with each named server as Claude Code defines it: in the repository's local scope (`projects` in `.claude.json`), else its `.mcp.json`, else the user scope (`.claude.json` is `$CLAUDE_CONFIG_DIR/.claude.json`, or `~/.claude.json`). `factory config` shows each phase's settings in effect, and each session log starts with a `factory_session` line recording them.

`scripts/cost-report.py` reads those logs and prints what the agents cost, per phase (with each model's share), per task and per session:

```
scripts/cost-report.py [--since YYYY-MM-DD] [--project NAME] [--root DIR]
```

The server has a file of its own, `~/.factory/server.toml`, read when it starts. Without it:

```toml
[server]
max_agents = 3         # how many agents the scheduler starts at once; at least 1
pass_interval_secs = 10 # the scheduler also looks at the queue this often, for tasks freed outside the server; 1 to 3600
allowed_origins = []   # more origins whose web pages may call the server, as "https://host[:port]"
allowed_hosts = []     # names the server may be reached by, as "lab" or "lab.example.ts.net"
```

The server answers to its IP addresses and to `localhost`. To reach it by a name, from the command line (`FACTORY_SERVER=http://lab:7777`), the app or a browser, list the name in `allowed_hosts` and start the server again; otherwise it refuses with `host-not-allowed`.

The desktop app's window, the front end's development server and the server's own pages may always call it; a page of any other origin is refused (`origin-not-allowed`). See [docs/server.md](docs/server.md#security).

An agent may also run the program of every command the project declared (`Bash(cargo *)` for the commands above; for `! grep …` or `FOO=1 cargo test` it is `grep` or `cargo`). A tool outside the list is refused without asking; `factory config` shows the list in effect.

Undeclared commands are simply not checked. That includes a phase's `checks`: the factory knows no plan format, so whether a plan validates or its tasks are done is checked only if the project declares a command for it. [playbooks/README.md](playbooks/README.md) has the checks for the OpenSpec set.

**A project is ready** when the server's machine has everything its agents need: `git`, the agent's command, `gh` logged in to GitHub, a `timeout_minutes` of at least 1 in `[agent]` and in each phase's agent table, every MCP server an `mcp_servers` names defined in Claude Code's MCP config, the program each phase check and each command runs (looked up in the server's `PATH`, or from the repository for a path such as `./check.sh`), and a usable playbook for each of the five agent phases. `factory init` and `factory projects` list what a project misses, and so does the app above its board. While a project is not ready, `plan`, `build` and `run` are refused with `project-not-ready` and the scheduler starts nothing in it; once it is ready, the scheduler starts its waiting tasks by itself. Adding a task, answering and everything else still work.

A playbook is a markdown file of instructions, shared by every project: `<name>` is `~/.factory/playbooks/<name>.md` and `<set>/<name>` is `~/.factory/playbooks/<set>/<name>.md`, a set being a folder of the library. `factory status <task>` shows the file for the task's phase, or why the phase has none it can use. See [docs/playbooks.md](docs/playbooks.md).

## Where things live

Nothing is written inside the repository. Everything is under `~/.factory/` (`FACTORY_HOME` changes the place):

- `~/.factory/<project>/`: each repository is a project, named after its directory: its `config.toml`, its tasks and, by default, their worktrees.
- `~/.factory/server.toml`: the server's config.
- `~/.factory/playbooks/`: the playbooks library, shared by every project.
- `~/.config/factory/client.toml`: the command line's `server`, on the machine you type on.

[docs/how-it-works.md](docs/how-it-works.md#where-things-are) has the full tree.

## Agent skills

`skills/` holds the protocol of each of the five agent phases (`factory-plan`, `factory-build`, `factory-verify`, `factory-publish`, `factory-revise`), followed around the project's playbook, plus `factory-next`, a driver for running a phase by hand in a Claude Code conversation (pause the scheduler for the project first). The phase skills are compiled into the binary, so nothing has to be installed. See [skills/README.md](skills/README.md).

## Further reading

- [docs/how-it-works.md](docs/how-it-works.md): what a command does, how the binary drives a task with agents, what an agent is told and what is checked, with diagrams.
- [docs/phases.md](docs/phases.md): each phase's contract, the terms used to define a phase, and the transition diagram.
- [docs/playbooks.md](docs/playbooks.md): how a project declares how each phase's work is done.
- [docs/server.md](docs/server.md): the factory as a server on an always-on machine, with every front end as a client (the design, and what is built of it).
- [docs/desktop-app.md](docs/desktop-app.md): the board, in the desktop app and in a browser.
- [docs/todo.md](docs/todo.md): open work: known gaps and ideas not built yet.
- [docs/testing.md](docs/testing.md): how the tests are organised, how to run them, and CI.
- [docs/mutation-testing.md](docs/mutation-testing.md): how strong the tests are, and how to check it.
