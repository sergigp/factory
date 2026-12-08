# factory

A CLI that moves tasks through the phases of a software factory: from an idea in the backlog, through planning, building, verification and publishing, to a pull request it watches through review and merges.

The binary owns the rules: task state, legal moves, gates and round caps. Agents do the work of a phase and report its outcome; the factory checks the gate itself and decides whether the task may move. Nothing an agent says is trusted without the gate.

The binary also starts the agents: its server spawns a fresh headless agent for each phase of every task that waits on one, waits for it, and goes on until the task waits on you. [docs/how-it-works.md](docs/how-it-works.md) walks through it with diagrams.

The factory runs as a server, `factory serve`, and every other verb is its client: start it on the machine that holds the repositories, and type the verbs there or on another machine. The server runs the agents by itself, a few at a time, so nothing has to stay open in a terminal. The desktop app is its client too, and so is a browser, a phone's included: the server serves the board as a page. See [docs/server.md](docs/server.md), and [Running on a server](#running-on-a-server) for an always-on machine.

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
| `crates/factory-core` | The library: task state, transitions, gates, round caps, storage, and the API every front end calls: a command or a query per verb. |
| `crates/factory-server` | `factory serve`: the core's API over HTTP, the stream of what changed, the scheduler that starts the agents, and, with the `web-ui` feature, the board as a web page. |
| `crates/factory-cli` | The `factory` binary: `serve`, and one thin command per verb, which parses arguments, sends the verb to the server and prints. |
| `apps/desktop` | The board: Tauri with React and TypeScript, a client of the factory server. See [docs/desktop-app.md](docs/desktop-app.md). |
| `deploy/` | The server as a systemd user service, for an always-on machine. See [Running on a server](#running-on-a-server). |
| `e2e-tests/` | The end-to-end suite: the board in a browser (Playwright) against a real `factory serve`, with a scripted agent and a fake `gh`. See [docs/testing.md](docs/testing.md#end-to-end). |
| `scripts/` | Scripts for working on the factory: `run-tests.sh` runs the test suites, the same way locally and in CI (see [docs/testing.md](docs/testing.md)); `update-factory.sh` builds it and (re)installs the service; `run-desktop.sh` runs the desktop app from the checkout (`tauri dev`). |
| `.github/` | CI: `scripts/run-tests.sh --ci` on every push to `main` and every pull request. |
| `skills/` | The agent skills, one per phase. |
| `docs/` | What the factory is and how it is built. |
| `openspec/` | The factory's own specs (`specs/`, what it does now) and the changes in flight (`changes/`), planned and archived with [OpenSpec](https://github.com/Fission-AI/OpenSpec). The `openspec-*` skills under `.claude/skills/` (linked to `.agents/skills/`) drive them. |
| `playbooks/` | How one kind of project does each phase: a first set for Rust projects planned with OpenSpec. See [playbooks/README.md](playbooks/README.md). |

## Quick start

```bash
factory serve &                                # the server: every other command talks to it, and it runs the agents
factory init                                   # create ~/.factory/<project>/config.toml
factory add "Add rate limiting to the API"     # capture a task in the backlog
factory plan add-rate-limiting-to-the-api      # worktree + branch; an agent plans, until the task waits on you
factory answer add-rate-limiting-to-the-api Q1=a   # if it asked: answer, and planning goes on
factory build add-rate-limiting-to-the-api     # the plan is good: agents build, verify and open the pull request
factory approve add-rate-limiting-to-the-api   # only if its route is human: then the factory merges it and removes worktree + branch
```

Every command but `serve` is a request to the server: `FACTORY_SERVER`, else `server` in `~/.config/factory/client.toml`, else `http://127.0.0.1:7777`. Nothing starts the server for you: without one a command fails with `server-unreachable`. The agents use the command line too: the server tells each one its own address in `FACTORY_SERVER`.

Your commands only change the task's state; the server's scheduler starts the agents. Whenever a task's next move is an agent's it starts one, the task that waits longest first and at most `max_agents` at once (3, unless `~/.factory/server.toml` says otherwise), and drives the task until it waits on you (`factory list --waiting`). `factory scheduler status` shows what runs and what waits, `factory scheduler pause` stops it starting agents, and `factory run <task>` starts one task now. `factory status <task>` shows the phase and the legal next commands. The phases need playbooks declared first: see [Configuration](#configuration).

## Running on a server

The factory can run on a machine that is always on (a home lab), as a systemd user service, and be reached over [Tailscale](https://tailscale.com) from a laptop and a phone. The machine needs systemd, Tailscale up, and what the agents use: `git`, `gh`, `claude`, `openspec`, and whatever your projects' checks need (a toolchain, say). [docs/server.md](docs/server.md#running-on-the-lab) says why it is made this way.

On the server, as the user the factory runs as, in a clone of this repository:

```bash
claude                                                             # log in once (/login): the agents' login
gh auth login && gh auth setup-git                                 # git pushes over HTTPS with gh's login

scripts/update-factory.sh                                          # builds, installs factory and its service, starts it (it creates ~/.factory)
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

| Phase | Who acts | What happens | Gate to leave |
|---|---|---|---|
| `backlog` | human | Task captured. | — (`plan`) |
| `planning` | agent, with questions | Task becomes an OpenSpec change in its worktree. | Change validates |
| `ready-to-build` | human | Plan waits for a verdict. | — (`build` / `feedback`) |
| `building` | agent | Change implemented. | Work committed, declared checks and `build`/`test`/`lint` pass |
| `verification` | agent (fresh) | Implementation audited and fixed. | Work committed, findings settled, declared checks and `build`/`test`/`lint` pass |
| `publishing` | agent | Branch pushed, PR opened, its complexity reported. | PR open |
| `review` | the factory, watching the PR | The server polls the PR with `gh`: rebases it when it is only behind, sends it to `revise` for comments, conflicts or red CI, to `merging` once it is ready for its route (`auto`, or `human` and approved). | — (the factory's own move; `approve`, `route`) |
| `revise` | agent | Comments answered (`factory comment`), conflicts resolved, CI fixed, work pushed. | Work pushed, comments answered, findings settled, declared checks and `build`/`test`/`lint` pass |
| `merging` | the factory | `gh pr merge`, then worktree and branch removed. | — (the factory's own move) |
| `closed` | — | Terminal. Worktree and branch removed on entry. | — |
| `cancelled` | — | Terminal, reachable from any non-terminal phase. | — |

### Outcomes

An agent ends a phase with `factory report <task> <outcome>` and stops. The report is a claim: the server then acts on it, checking the gate before the task moves (`factory advance` does the same by hand).

| From | Outcome | To |
|---|---|---|
| planning | `done` | ready-to-build |
| building | `done` | verification |
| building, verification | `plan-gap` | planning, blocked until `factory answer` |
| verification | `done` | publishing |
| publishing | `done` | review |
| revise | `done` | review |
| planning, building, verification, publishing, revise | `needs-human` | stays, blocked until `factory answer` |

`plan-gap` and `needs-human` require `--reason`. With `done` in publishing and revise the agent also says how hard the pull request is to judge: `--complexity <low|medium|high> --complexity-reason "<text>" [--deploy-steps] [--manual-rollback]`.

The moves of `review` and `merging` are the factory's own: no agent works there. A pull request only behind its base branch is rebased and force-pushed (with lease) by the factory; comments, conflicts or red CI start a revise round; a pull request merged or closed on GitHub closes the task.

### Merge route

Each task's pull request has a route: `auto`, the factory merges it once green, or `human`, it waits for a person's approval after the last push (an `APPROVED` review of the head commit, or a `/approve` comment, which `factory approve` posts). It is `human` when no complexity was reported, the complexity is above `[review] auto_merge`, the PR touches a `human_paths` glob, the last report has deploy steps or a manual rollback, a finding ever needed a decision, a revise finding is above `low`, a `human_checks` command fails, or a person forced it with `factory route`. A `human` route stays `human` until a person sets `auto`, refused while a rule applies. The pull request carries a `route:auto` or `route:human` label.

### Gates and round caps

`done` is gated: before acting on it, the factory runs the phase's checks itself. If they pass, the task moves. If they fail, the task stays in its phase and a round is counted. Past the cap the task is blocked until a human answers:

| Phase | Failed rounds allowed |
|---|---|
| planning | 2 |
| building | 2 |
| verification | 2 |
| publishing | 1 |
| revise | 2 |

The review ⇄ revise loop has its own cap, `[review] max_rounds` revise rounds (3 by default): reached, the task is blocked in review until a person answers.

An agent that ends without reporting anything (it crashed, ran out of time, or just stopped) counts as a failed round too. `factory answer` unblocks the task and resets the count.

A blocked task shows `blocked: <reason>` in `factory status` and `factory list`. It stays in its phase: blocked is not a phase.

Every gate of a phase where an agent works also checks that no question the agent asked is still open: an agent that asks must report `needs-human`, not `done`.

## Commands

All commands accept `--json` for machine-readable output; an error is then `{ "error": "<message>", "code": "<code>" }` with a non-zero exit code (see [Error codes](#error-codes)).

Every command acts on the repository you are in, which the server finds from your directory: that works on the server's machine. `--project <name>` picks a project by its name under `~/.factory/` instead, from any directory and from another machine (`factory projects` lists them); `init` ignores it and takes `--repository` instead.

| Command | What it does |
|---|---|
| `serve [--listen <address>]… [--allow-all-interfaces]` | Start the factory server: the HTTP API every other command is a client of, and the scheduler that starts the agents. Listens on `127.0.0.1:7777` by default; repeat `--listen` for more addresses, like the machine's tailnet address. Refuses `0.0.0.0` and `::` unless `--allow-all-interfaces` is given. Stopping it (SIGTERM, Ctrl-C, closing its terminal) stops the agents at work: their tasks stay in their phase, and a fresh agent is started for each when the server is back. |
| `init [--repository <path>]` | Set the factory up for the current repository (keeps an existing config), or for the one at `--repository`, an absolute path on the server's machine: that is how a project is set up from another machine. Nothing is written inside the repository. |
| `config` | Show the configuration in effect. |
| `projects` | List every project the factory is set up for, from any directory. |
| `add <description> [--slug <slug>] [--image <path>]…` | Capture a task in the backlog. The slug names the task, its branch and its OpenSpec change; derived from the first 6 words of the description when omitted (max 50 chars). `--image`, repeated, attaches images for the agents (PNG, JPEG, GIF or WebP, at most 10 MiB each, the type from the extension): every one is read and checked before the task is added, then attached in order. |
| `edit <task> <description>` | Rewrite the description of a task in the backlog, and only there. A new description clears the title, which the title agent makes again; the same description changes nothing. |
| `list [--waiting] [--all]` | List tasks with their phase, whether an agent is running them, and how many questions and findings wait for you. `--waiting` shows only those whose next move is yours: backlog, plan to judge, blocked, or a pull request waiting for your approval. `--all` lists the tasks of every project, from any directory. Tasks closed or cancelled before today are left out. |
| `list --archived [--sort S] [--offset N] [--limit N]` | List the tasks closed or cancelled before today, a page at a time (50 by default), with their agent time and cost: newest first, or by `--sort` `cost` or `longest`. |
| `status <task>` | Show a task, its worktree, branch and files, who makes the next move, and the commands that are legal for it now. |
| `history <task>` | Show everything that happened to a task, oldest first. |
| `log <task>` | Show the task's timeline, oldest first: its history, its agent sessions with how each ended and what it reported, the runs that failed and each gate round with its checks. |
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
| `answer <task> [Q1=<answer>…] [F2=fix\|leave\|plan…] [comment] [--image <path>]…` | Answer a blocked task so it resumes in its phase. `--image` attaches images first, as with `add`. Questions by id, with an option's letter or your own words; the task stays blocked while a question is still open, and a comment alone is refused with `questions-pending` until every question has an answer. Findings of verification by id: `fix`, `leave`, or `plan` when the code is right and the plan must change; the task stays blocked while one still waits for a decision. |
| `question add <task> --question … [--context …] [--option …]… --recommendation …` | Ask a human something. |
| `question list <task> [--open]` | List what a task asked, with the answers. |
| `finding add <task> --severity … --category … --location … --summary … --status … [--risk … --recommendation …]` | Record something verification found. |
| `finding list <task> [--markdown]` | List a task's findings, the worst first. `--markdown` prints the verification report for the pull request. |
| `finding fixed <task> <id>…` | Mark findings as fixed: the ones a human decided to fix, and the `plan-gap` ones once the plan covers them. |
| `comment <task> <comment-id> <done\|question\|follow-up\|finding> --note "<line>" [--reply "<text>"] [--finding <id>] [--question <id>]` | An agent records what it did with a comment of the pull request, in revise. With `--reply` the factory posts the answer in the comment's thread; `follow-up` creates a backlog task linked to this one. |
| `comments <task>` | List the comments of a task's pull request, with their outcomes. |
| `route <task> <human\|auto> [--reason <text>]` | Set the merge route: `human` always, `auto` only when no rule forces `human`. |
| `approve <task>` | Approve the pull request of a task in review with route `human`: posts an `/approve` comment, and the factory merges it at its next watch. |
| `close <task>` | Review or merging → closed, once its pull request is merged: remove the task's worktree and branch. The factory closes merged tasks itself; this is for one it left, such as a task blocked in merging by uncommitted files. |
| `cancel <task> [--force]` | Close the task's open PR and remove its worktree; the branch is kept. Refuses if there are uncommitted files, unless `--force`. |
| `remove <task>` | Delete the record of a backlog, cancelled or closed task, freeing its slug. |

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
| `not-in-verification` | Findings recorded or decided outside verification. |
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
playbook = "shared/revise-round"

# How the factory watches a task's pull request, and whether it merges it alone.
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

Nothing is written inside the repository. Each repository is a project under `~/.factory/` (`FACTORY_HOME` changes the place):

- `~/.factory/playbooks/`: the playbooks library, shared by every project: `<name>.md`, or `<set>/<name>.md` in a set's folder, with the files the playbooks reference (`<set>/references/`). Usually a symlink to a library kept in its own repository.
- `~/.factory/server.toml`: the server's config, and next to it `~/.factory/scheduler.json`: what the scheduler is paused for.
- `~/.factory/<project>/config.toml`: the project's config. A second repository with the same directory name is refused, and so is one named `playbooks`.
- `~/.factory/<project>/tasks/<slug>/task.json`: task records, with the task's `findings.json` (what verification found), `questions.json` (what it asked a human, and the answers), `comments.json` (its pull request's comments and their outcomes), `exploration.md` (planning's notes), `logs/factory.jsonl` (what the factory did with the task: runs that failed, sessions' ends, gate rounds) and `logs/agents/` (what each agent printed, one file per session, `<time>-<phase>.jsonl`, with `-2`, `-3`… for sessions started in the same second) next to it. Writes are serialised with per-task file locks; a second lock per task says an agent is running it.
- `~/.factory/<project>/worktrees/<slug>`: task worktrees by default, outside the repository so its tools never see a second copy of the code.

## Agent skills

The `skills/` directory holds the instructions of each phase (`factory-plan`, `factory-build`, `factory-verify`, `factory-publish`, `factory-revise`): the protocol an agent follows around the project's playbook. They are compiled into the binary, which sends the phase's skill as the prompt of the agent it starts, so nothing has to be installed. They are also Claude Code skills, with `factory-next` as a driver, for running a phase by hand in a conversation: pause the scheduler for the project first (`factory --project <name> scheduler pause`), or the server starts its own agent for the task. See [skills/README.md](skills/README.md).

## Further reading

- [docs/how-it-works.md](docs/how-it-works.md): what a command does, how the binary drives a task with agents, what an agent is told and what is checked, with diagrams.
- [docs/phases.md](docs/phases.md): each phase's contract, the terms used to define a phase, and the transition diagram.
- [docs/playbooks.md](docs/playbooks.md): how a project declares how each phase's work is done.
- [docs/server.md](docs/server.md): the factory as a server on an always-on machine, with every front end as a client (the design, and what is built of it).
- [docs/desktop-app.md](docs/desktop-app.md): the board, in the desktop app and in a browser.
- [docs/todo.md](docs/todo.md): open work: known gaps and ideas not built yet.
- [docs/testing.md](docs/testing.md): how the tests are organised, how to run them, and CI.
- [docs/mutation-testing.md](docs/mutation-testing.md): how strong the tests are, and how to check it.
